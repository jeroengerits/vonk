use super::{
    GpuError, Matrix4, Skin, Surface, Track, Transform3, V, Values, Vector4, error, rotation,
};
use std::collections::BTreeSet;

const HEADER: &[u8] = b"VSKN\x01\0\0\0";
const MULTI: &[u8] = b"VSKN\x02\0\0\0";
const LIMIT: usize = 256 * 1024 * 1024;
const ROOT: u32 = u32::MAX;

fn count(out: &mut Vec<u8>, n: usize) -> Result<(), GpuError> {
    out.extend(u32::try_from(n).map_err(error)?.to_le_bytes());
    Ok(())
}

fn floats(out: &mut Vec<u8>, values: impl IntoIterator<Item = f32>) {
    out.extend(values.into_iter().flat_map(f32::to_le_bytes));
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], GpuError> {
        let (bytes, rest) = self
            .0
            .split_at_checked(n)
            .ok_or_else(|| error("truncated skin"))?;
        self.0 = rest;
        Ok(bytes)
    }

    fn word(&mut self) -> Result<u32, GpuError> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().map_err(error)?))
    }

    fn length(&mut self, stride: usize, max: usize) -> Result<usize, GpuError> {
        let n = self.word()? as usize;
        if n == 0 || n > max || n > self.0.len() / stride {
            return Err(error("invalid skin count"));
        }
        Ok(n)
    }

    fn numbers<const N: usize>(&mut self) -> Result<[f32; N], GpuError> {
        let mut values = [0.; N];
        for value in &mut values {
            *value = f32::from_bits(self.word()?);
            if !value.is_finite() {
                return Err(error("nonfinite skin data"));
            }
        }
        Ok(values)
    }

    fn vector(&mut self) -> Result<V, GpuError> {
        Ok(V::from_array(self.numbers()?))
    }
}

fn hierarchy(parents: &[Option<usize>]) -> Result<Vec<usize>, GpuError> {
    let mut children = vec![Vec::new(); parents.len()];
    let mut order = Vec::new();
    for (i, parent) in parents.iter().enumerate() {
        if let Some(p) = parent {
            children[*p].push(i);
        } else {
            order.push(i);
        }
    }
    let mut cursor = 0;
    while let Some(&node) = order.get(cursor) {
        order.extend_from_slice(&children[node]);
        cursor += 1;
    }
    if order.len() != parents.len() {
        return Err(error("cyclic skin hierarchy"));
    }
    Ok(order)
}

impl Skin {
    /// Encodes a single primitive as VSKN v1 or multiple primitives as VSKN v2.
    ///
    /// Original quaternion components preserve the importer's single normalization
    /// step so sampling does not accumulate rounding errors across round trips.
    ///
    /// # Errors
    /// Rejects inconsistent geometry, unsupported counts and records over 256 MiB.
    pub fn cook(&self) -> Result<Vec<u8>, GpuError> {
        if self.rest.len() > 65536 || self.clips.len() > 65536 {
            return Err(error("unsupported skin size"));
        }
        let mut out = if self.additional.is_empty() {
            HEADER.to_vec()
        } else {
            let mut out = MULTI.to_vec();
            count(&mut out, self.additional.len() + 1)?;
            out
        };
        for i in 0..=self.additional.len() {
            let (part, influences) = self.primitive(i)?;
            if part.mesh.vertex_count() != influences.len() / 32 {
                return Err(error("invalid skin geometry"));
            }
            let surface = part.cook()?;
            if out
                .len()
                .saturating_add(4)
                .saturating_add(surface.len())
                .saturating_add(influences.len())
                > LIMIT
            {
                return Err(error("skin exceeds 256 MiB"));
            }
            count(&mut out, surface.len())?;
            out.extend(surface);
            out.extend_from_slice(influences);
        }
        count(&mut out, self.rest.len())?;
        for (i, local) in self.rest.iter().enumerate() {
            out.extend(self.parents[i].map_or(ROOT, |p| p as u32).to_le_bytes());
            floats(&mut out, local.translation.to_array());
            floats(&mut out, self.rest_rotations[i]);
            floats(&mut out, local.scale.to_array());
        }
        count(&mut out, self.joints.len())?;
        for (&node, matrix) in self.joints.iter().zip(&self.inverse) {
            count(&mut out, node)?;
            for row in matrix.rows {
                floats(&mut out, row.to_array());
            }
        }
        count(&mut out, self.clips.len())?;
        for clip in &self.clips {
            count(&mut out, clip.len())?;
            for track in clip {
                count(&mut out, track.node)?;
                let kind = match track.values {
                    Values::Position(_) => 0,
                    Values::Rotation(_) => 1,
                    Values::Scale(_) => 2,
                };
                out.extend((kind + 4 * u32::from(track.linear)).to_le_bytes());
                count(&mut out, track.times.len())?;
                floats(&mut out, track.times.iter().copied());
                match &track.values {
                    Values::Position(v) | Values::Scale(v) => {
                        for key in v {
                            floats(&mut out, key.to_array());
                        }
                    }
                    Values::Rotation(v) => {
                        for key in v {
                            floats(&mut out, key.source);
                        }
                    }
                }
            }
        }
        if out.len() > LIMIT {
            return Err(error("skin exceeds 256 MiB"));
        }
        Ok(out)
    }

    /// Loads a VSKN v1 or v2 skin without a glTF importer or graphics device.
    ///
    /// # Errors
    /// Rejects records over 256 MiB, invalid surfaces, influences, trees, inverse
    /// binds, clips, keyframes, unsupported versions and trailing bytes.
    pub fn from_cooked(bytes: &[u8]) -> Result<Self, GpuError> {
        if bytes.len() > LIMIT {
            return Err(error("skin exceeds 256 MiB"));
        }
        let (mut r, parts) = if let Some(rest) = bytes.strip_prefix(HEADER) {
            (Reader(rest), 1)
        } else if let Some(rest) = bytes.strip_prefix(MULTI) {
            let mut r = Reader(rest);
            let n = r.length(4, super::MAX_PRIMITIVES)?;
            if n < 2 {
                return Err(error("expected multiple primitives"));
            }
            (r, n)
        } else {
            return Err(error("unsupported cooked skin"));
        };
        let mut surfaces = Vec::with_capacity(parts);
        for _ in 0..parts {
            let size = r.length(1, LIMIT)?;
            let surface = Surface::from_cooked(r.take(size)?)?;
            let influences = r.take(surface.mesh.vertex_count() * 32)?;
            surfaces.push((surface, influences));
        }
        let nodes = r.length(44, 65536)?;
        let mut parents = Vec::with_capacity(nodes);
        let mut rest = Vec::with_capacity(nodes);
        let mut rest_rotations = Vec::with_capacity(nodes);
        for _ in 0..nodes {
            let parent = r.word()?;
            if parent != ROOT && parent as usize >= nodes {
                return Err(error("invalid skin parent"));
            }
            parents.push((parent != ROOT).then_some(parent as usize));
            let translation = r.vector()?;
            let q = rotation(r.numbers()?)?;
            rest_rotations.push(q.source);
            rest.push(Transform3 {
                translation,
                rotation: q.unit,
                scale: r.vector()?,
            });
        }
        let order = hierarchy(&parents)?;
        let n = r.length(68, nodes)?;
        let mut joints = Vec::with_capacity(n);
        let mut inverse = Vec::with_capacity(n);
        let mut used = BTreeSet::new();
        for _ in 0..n {
            let node = r.word()? as usize;
            if node >= nodes || !used.insert(node) {
                return Err(error("invalid skin joint"));
            }
            let mut m = Matrix4::IDENTITY;
            for row in &mut m.rows {
                *row = Vector4::from_array(r.numbers()?);
            }
            if m.try_inverse().is_none() {
                return Err(error("invalid inverse bind"));
            }
            joints.push(node);
            inverse.push(m);
        }
        for (_, influences) in &surfaces {
            let mut weights = Reader(influences);
            while !weights.0.is_empty() {
                for _ in 0..4 {
                    if weights.word()? as usize >= n {
                        return Err(error("invalid influence index"));
                    }
                }
                let w = weights.numbers::<4>()?;
                if w.iter().any(|v| !(0.0..=1.0).contains(v))
                    || (w.iter().sum::<f32>() - 1.).abs() > 1e-5
                {
                    return Err(error("invalid skin weights"));
                }
            }
        }
        let clip_count = r.length(32, 65536)?;
        let mut clips = Vec::with_capacity(clip_count);
        let mut durations = Vec::with_capacity(clip_count);
        for _ in 0..clip_count {
            let tracks = r.length(28, nodes * 3)?;
            let mut clip = Vec::with_capacity(tracks);
            let mut seen = BTreeSet::new();
            let mut duration = 0_f32;
            for _ in 0..tracks {
                let node = r.word()? as usize;
                let tag = r.word()?;
                let kind = tag & 3;
                if node >= nodes || tag > 6 || kind == 3 || !seen.insert((node, kind)) {
                    return Err(error("invalid skin channel"));
                }
                let keys = r.length(if kind == 1 { 20 } else { 16 }, LIMIT)?;
                let mut times = Vec::with_capacity(keys);
                for _ in 0..keys {
                    let [t] = r.numbers()?;
                    if t < 0. || times.last().is_some_and(|&last| last >= t) {
                        return Err(error("invalid key time"));
                    }
                    duration = duration.max(t);
                    times.push(t);
                }
                let values = if kind == 1 {
                    Values::Rotation(
                        (0..keys)
                            .map(|_| rotation(r.numbers()?))
                            .collect::<Result<_, _>>()?,
                    )
                } else {
                    let v = (0..keys).map(|_| r.vector()).collect::<Result<_, _>>()?;
                    if kind == 0 {
                        Values::Position(v)
                    } else {
                        Values::Scale(v)
                    }
                };
                clip.push(Track {
                    node,
                    times,
                    linear: tag >= 4,
                    values,
                });
            }
            clips.push(clip);
            durations.push(duration);
        }
        if !r.0.is_empty() {
            return Err(error("trailing skin bytes"));
        }
        let (surface, influences) = surfaces.remove(0);
        Ok(Self {
            surface,
            influences: influences.to_vec(),
            additional: surfaces.into_iter().map(|(s, w)| (s, w.to_vec())).collect(),
            joints,
            inverse,
            parents,
            order,
            rest,
            rest_rotations,
            clips,
            durations,
        })
    }
}
