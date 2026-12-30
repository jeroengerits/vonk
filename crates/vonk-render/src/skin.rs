//! Local-space glTF clip evaluation and joint palettes.
#[cfg(feature = "gltf")]
use crate::model;
use crate::{GpuError, PbrMaterial, Surface, gpu::error};
#[cfg(feature = "gltf")]
use gltf::animation::{Interpolation, util::ReadOutputs};
use vonk_math::{Matrix4, Quaternion, Radians, Rotation3, Transform3, Vector3 as V, Vector4};

#[path = "cooked_skin.rs"]
mod cooked;

struct JointRotation {
    source: [f32; 4],
    unit: Rotation3,
}

enum Values {
    Position(Vec<V>),
    Scale(Vec<V>),
    Rotation(Vec<JointRotation>),
}
struct Track {
    node: usize,
    times: Vec<f32>,
    linear: bool,
    values: Values,
}

const MAX_PRIMITIVES: usize = 1024;

/// Skinned mesh primitives sharing a node forest, joint palette and clips.
pub struct Skin {
    /// First primitive in declaration order. Use [`Skin::surfaces`] for all primitives.
    pub surface: Surface<PbrMaterial>,
    influences: Vec<u8>,
    additional: Vec<(Surface<PbrMaterial>, Vec<u8>)>,
    pub(crate) joints: Vec<usize>,
    inverse: Vec<Matrix4>,
    parents: Vec<Option<usize>>,
    order: Vec<usize>,
    rest: Vec<Transform3>,
    rest_rotations: Vec<[f32; 4]>,
    clips: Vec<Vec<Track>>,
    durations: Vec<f32>,
}

fn rotation(q: [f32; 4]) -> Result<JointRotation, GpuError> {
    let unit = Quaternion::from_array(q)
        .try_normalize()
        .ok_or_else(|| error("invalid joint rotation"))?;
    Ok(JointRotation { source: q, unit })
}
#[cfg(feature = "gltf")]
fn vectors(values: impl Iterator<Item = [f32; 3]>) -> Result<Vec<V>, GpuError> {
    values
        .map(|v| {
            let v = V::from_array(v);
            v.is_finite()
                .then_some(v)
                .ok_or_else(|| error("invalid animation vector"))
        })
        .collect()
}

/// Imports a self-contained glTF or GLB with one skin and one mesh of up to 1,024 opaque primitives.
///
/// Supports four influences per vertex, TRS nodes, and linear or step clips.
/// The returned poses are in asset space, including ancestors of the joints.
///
/// # Errors
/// Rejects external buffers, malformed trees, invalid joint indices or weights,
/// missing animations, unsupported channels and inconsistent accessor counts.
#[cfg(feature = "gltf")]
pub fn import_skin(bytes: &[u8]) -> Result<Skin, GpuError> {
    use gltf::accessor::{DataType::*, Dimensions::*};
    let (doc, buffers) = model::parse(bytes)?;
    let mut instances = doc.nodes().filter(|n| n.mesh().is_some());
    if doc.skins().len() != 1
        || doc.meshes().len() != 1
        || instances.next().and_then(|n| n.skin()).is_none()
        || instances.next().is_some()
    {
        return Err(error("expected a single skinned mesh node"));
    }
    let primitives = doc
        .meshes()
        .next()
        .ok_or_else(|| error("missing mesh"))?
        .primitives();
    if !(1..=MAX_PRIMITIVES).contains(&primitives.len()) {
        return Err(error("invalid skinned primitive count"));
    }
    let surfaces = model::surfaces(&doc, &buffers, true)?;
    let skin = doc.skins().next().ok_or_else(|| error("missing skin"))?;
    let joints: Vec<_> = skin.joints().map(|n| n.index()).collect();
    if joints.is_empty()
        || joints
            .iter()
            .collect::<std::collections::BTreeSet<_>>()
            .len()
            != joints.len()
    {
        return Err(error("empty or duplicate joints"));
    }
    let read = |b: gltf::Buffer<'_>| Some(buffers[b.index()].as_slice());
    if skin
        .inverse_bind_matrices()
        .is_some_and(|a| (a.data_type(), a.dimensions()) != (F32, Mat4))
    {
        return Err(error("expected float MAT4 inverse binds"));
    }
    let inverse: Vec<_> = match skin.reader(read).read_inverse_bind_matrices() {
        Some(mats) => mats
            .map(|cols| Matrix4::from_cols(cols.map(Vector4::from_array)))
            .collect(),
        None => vec![Matrix4::IDENTITY; joints.len()],
    };
    if inverse.len() != joints.len()
        || inverse
            .iter()
            .any(|m| !m.is_finite() || m.try_inverse().is_none())
    {
        return Err(error("invalid inverse bind matrices"));
    }
    let mut parts = Vec::with_capacity(surfaces.len());
    for (surface, primitive) in surfaces.into_iter().zip(primitives) {
        if primitive.morph_targets().len() != 0
            || primitive.attributes().any(|(s, _)| {
                matches!(
                    s,
                    gltf::Semantic::Joints(1..) | gltf::Semantic::Weights(1..)
                )
            })
        {
            return Err(error("unsupported morph targets or extra joint sets"));
        }
        let reader = primitive.reader(read);
        for (semantic, a) in primitive.attributes() {
            match semantic {
                gltf::Semantic::Joints(0)
                    if !matches!((a.data_type(), a.dimensions()), (U8 | U16, Vec4))
                        || a.normalized() =>
                {
                    return Err(error("expected unsigned joint indices"));
                }
                gltf::Semantic::Weights(0)
                    if a.dimensions() != Vec4
                        || !matches!(
                            (a.data_type(), a.normalized()),
                            (U8 | U16, true) | (F32, false)
                        ) =>
                {
                    return Err(error("expected float or normalized weights"));
                }
                _ => {}
            }
        }
        let ids = reader
            .read_joints(0)
            .ok_or_else(|| error("missing JOINTS_0"))?
            .into_u16();
        let weights = reader
            .read_weights(0)
            .ok_or_else(|| error("missing WEIGHTS_0"))?
            .into_f32();
        let count = reader
            .read_positions()
            .ok_or_else(|| error("missing positions"))?
            .len();
        if ids.len() != count || weights.len() != count {
            return Err(error("skin attribute count mismatch"));
        }
        let mut influences = Vec::with_capacity(count * 32);
        for (indices, w) in ids.zip(weights) {
            let sum = w.iter().sum::<f32>();
            if indices.iter().any(|&i| usize::from(i) >= joints.len())
                || w.iter().any(|x| !(0.0..=1.).contains(x))
                || sum <= 0.
            {
                return Err(error("invalid joint index or weight"));
            }
            for i in indices {
                influences.extend(u32::from(i).to_le_bytes());
            }
            for x in w {
                influences.extend((x / sum).to_le_bytes());
            }
        }
        parts.push((surface, influences));
    }
    let (surface, influences) = parts.remove(0);
    let mut parents = vec![None; doc.nodes().len()];
    let mut rest = Vec::new();
    let mut rest_rotations = Vec::new();
    for node in doc.nodes() {
        for child in node.children() {
            if parents[child.index()].replace(node.index()).is_some() {
                return Err(error("multiple parents"));
            }
        }
        let gltf::scene::Transform::Decomposed {
            translation,
            rotation: q,
            scale,
        } = node.transform()
        else {
            return Err(error("expected TRS nodes"));
        };
        let local = Transform3 {
            translation: V::from_array(translation),
            rotation: rotation(q)?.unit,
            scale: V::from_array(scale),
        };
        if !local.translation.is_finite() || !local.scale.is_finite() {
            return Err(error("invalid bind transform"));
        }
        rest.push(local);
        rest_rotations.push(q);
    }
    let nodes = doc.nodes().collect::<Vec<_>>();
    let mut order = nodes
        .iter()
        .filter(|n| parents[n.index()].is_none())
        .map(|n| n.index())
        .collect::<Vec<_>>();
    let mut cursor = 0;
    while let Some(&node) = order.get(cursor) {
        order.extend(nodes[node].children().map(|n| n.index()));
        cursor += 1;
    }
    if order.len() != nodes.len() {
        return Err(error("cyclic node tree"));
    }
    let mut clips = Vec::new();
    let mut durations = Vec::new();
    for animation in doc.animations() {
        let mut tracks = Vec::new();
        let mut duration = 0_f32;
        let mut seen = std::collections::BTreeSet::new();
        for channel in animation.channels() {
            let node = channel.target().node().index();
            let linear = match channel.sampler().interpolation() {
                Interpolation::Step => false,
                Interpolation::Linear => true,
                _ => return Err(error("unsupported cubic spline")),
            };
            let input = channel.sampler().input();
            let output = channel.sampler().output();
            let valid = match channel.target().property() {
                gltf::animation::Property::Rotation => {
                    output.dimensions() == Vec4
                        && matches!(
                            (output.data_type(), output.normalized()),
                            (F32, false) | (U8 | U16 | I8 | I16, true)
                        )
                }
                gltf::animation::Property::Translation | gltf::animation::Property::Scale => {
                    (output.data_type(), output.dimensions()) == (F32, Vec3)
                }
                _ => false,
            };
            if (input.data_type(), input.dimensions()) != (F32, Scalar) || !valid {
                return Err(error("invalid animation accessors"));
            }
            let reader = channel.reader(read);
            let times: Vec<_> = reader
                .read_inputs()
                .ok_or_else(|| error("missing key times"))?
                .collect();
            if times.is_empty()
                || times.iter().any(|&t| !t.is_finite() || t < 0.)
                || times.windows(2).any(|p| p[0] >= p[1])
            {
                return Err(error("expected increasing key times"));
            }
            duration = duration.max(times[times.len() - 1]);
            let values = match reader
                .read_outputs()
                .ok_or_else(|| error("missing key values"))?
            {
                ReadOutputs::Translations(v) => Values::Position(vectors(v)?),
                ReadOutputs::Scales(v) => Values::Scale(vectors(v)?),
                ReadOutputs::Rotations(v) => {
                    Values::Rotation(v.into_f32().map(rotation).collect::<Result<_, _>>()?)
                }
                _ => return Err(error("unsupported morph animation")),
            };
            let (property, len) = match &values {
                Values::Position(v) => (0, v.len()),
                Values::Rotation(v) => (1, v.len()),
                Values::Scale(v) => (2, v.len()),
            };
            if len != times.len() || !seen.insert((node, property)) {
                return Err(error("mismatched or duplicate channel"));
            }
            tracks.push(Track {
                node,
                times,
                linear,
                values,
            });
        }
        if tracks.is_empty() {
            return Err(error("empty clip"));
        }
        clips.push(tracks);
        durations.push(duration);
    }
    if clips.is_empty() {
        return Err(error("missing clips"));
    }
    Ok(Skin {
        surface,
        influences,
        additional: parts,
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

/// Two-bone reach controls applied after sampling animation clips.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TwoBoneIk {
    /// Upper and lower joint indices in skin palette order, directly parented.
    pub joints: [usize; 2],
    /// End effector offset in the lower joint's local frame.
    pub tip: V,
    /// Desired tip position in model space before instancing.
    pub target: V,
    /// Model-space point on the desired elbow side of the reach axis.
    pub pole: V,
    /// Minimum and maximum elbow flexion in radians from straight (zero) to folded (π).
    pub bend: [f32; 2],
    /// Maximum upper bone swing from its animated direction in radians, in `0..=π`.
    pub swing: f32,
    /// Local rotation blend from the animated pose (zero) to the constrained pose (one).
    pub weight: f32,
}

fn turn(from: V, to: V, plane: V, limit: f32) -> Result<Rotation3, GpuError> {
    let cross = from.cross(to);
    let angle = cross.length().atan2(from.dot(to)).min(limit);
    let axis = if cross.length() > 1e-6 {
        cross
    } else {
        let fallback = if from.x.abs() < 0.8 { V::X } else { V::Y };
        (plane - from * plane.dot(from))
            .try_normalize()
            .unwrap_or_else(|| from.cross(fallback))
    };
    Rotation3::try_from_axis_angle(axis, Radians::new(angle))
        .ok_or_else(|| error("invalid IK rotation"))
}

impl TwoBoneIk {
    fn solve(self, skin: &Skin, local: &mut [Transform3]) -> Result<(), GpuError> {
        use std::f32::consts::PI;
        let [lo, hi] = self.bend;
        if !(0.0..=1.).contains(&self.weight)
            || !(0.0..=PI).contains(&self.swing)
            || !(0.0..=PI).contains(&lo)
            || !(lo..=PI).contains(&hi)
            || !self.target.is_finite()
            || !self.pole.is_finite()
            || !self.tip.is_finite()
        {
            return Err(error("invalid IK controls"));
        }
        let [Some(&upper), Some(&lower)] = self.joints.map(|i| skin.joints.get(i)) else {
            return Err(error("missing IK joint"));
        };
        if skin.parents[lower] != Some(upper) {
            return Err(error("IK requires consecutive joints"));
        }
        let mut matrix = Matrix4::IDENTITY;
        let mut orientation = Rotation3::IDENTITY;
        let mut ancestor = Some(lower);
        while let Some(i) = ancestor {
            let t = local[i];
            if t.scale.x <= 0. || t.scale.x != t.scale.y || t.scale.x != t.scale.z {
                return Err(error("IK requires positive uniform scale"));
            }
            if i != lower {
                matrix = t.to_affine().to_matrix4() * matrix;
                orientation = t.rotation * orientation;
            }
            ancestor = skin.parents[i];
        }
        let root = matrix.transform_point3(V::ZERO);
        let arm = matrix.transform_vector3(local[lower].translation);
        let forearm =
            matrix.transform_vector3(local[lower].rotation * self.tip * local[lower].scale.x);
        let goal = self.target - root;
        let pole = self.pole - root;
        let (a, b, d) = (arm.length(), forearm.length(), goal.length());
        if ![a, b, d, pole.length()].iter().all(|v| v.is_finite()) || a <= 1e-6 || b <= 1e-6 {
            return Err(error("degenerate IK chain"));
        }
        if self.weight == 0. {
            return Ok(());
        }
        let axis = if d > 1e-6 { goal / d } else { arm / a };
        let perpendicular = |v: V| {
            let v = v - axis * v.dot(axis);
            (v.length() > 1e-6).then(|| v.normalize())
        };
        let side = perpendicular(pole)
            .or_else(|| perpendicular(arm))
            .unwrap_or_else(|| {
                axis.cross(if axis.x.abs() < 0.8 { V::X } else { V::Y })
                    .normalize()
            });
        let plane = axis.cross(side);
        let (a, b, d) = (f64::from(a), f64::from(b), f64::from(d));
        let cosine = ((d * d - a * a - b * b) / (2. * a * b)).clamp(-1., 1.);
        let bend = cosine
            .acos()
            .clamp(f64::from(lo), f64::from(hi))
            .min(std::f64::consts::PI);
        let lift = (b * bend.sin()).atan2(a + b * bend.cos());
        let direction = |angle: f64| axis * (angle.cos() as f32) + side * (angle.sin() as f32);
        let first = direction(lift);
        let second = direction(lift - bend);
        let full = turn(arm.normalize(), first, plane, PI)?;
        let limited = turn(arm.normalize(), first, plane, self.swing)?;
        // Express the elbow correction under the full swing so limiting the
        // shoulder rotates both segments together and preserves flexion.
        let lower_world = full * orientation * local[lower].rotation;
        let elbow = turn(full * forearm.normalize(), second, plane, PI)?;
        let corrections = [
            orientation.inverse() * limited * orientation,
            lower_world.inverse() * elbow * lower_world,
        ];
        for (i, delta) in [upper, lower].into_iter().zip(corrections) {
            let original = local[i].rotation;
            local[i].rotation = original
                .slerp(original * delta, self.weight)
                .ok_or_else(|| error("invalid IK blend"))?;
        }
        Ok(())
    }
}

impl Skin {
    /// Iterates bind surfaces in primitive order, starting with [`Skin::surface`].
    ///
    /// Use the enumeration index with [`crate::Gpu3::upload_skin_primitive`].
    pub fn surfaces(&self) -> impl Iterator<Item = &Surface<PbrMaterial>> {
        std::iter::once(&self.surface).chain(self.additional.iter().map(|(surface, _)| surface))
    }

    pub(crate) fn primitive(
        &self,
        index: usize,
    ) -> Result<(&Surface<PbrMaterial>, &[u8]), GpuError> {
        if index == 0 {
            return Ok((&self.surface, &self.influences));
        }
        let (surface, weights) = self
            .additional
            .get(index - 1)
            .ok_or_else(|| error("unknown skin primitive"))?;
        Ok((surface, weights))
    }

    /// Last key time in seconds for each clip.
    pub fn durations(&self) -> &[f32] {
        &self.durations
    }

    fn sample(&self, (clip, time): (usize, f32)) -> Result<Vec<Transform3>, GpuError> {
        let tracks = self.clips.get(clip).ok_or_else(|| error("unknown clip"))?;
        if !time.is_finite() {
            return Err(error("invalid sampling time"));
        }
        let mut local = self.rest.clone();
        for track in tracks {
            let t = &track.times;
            let i = t.partition_point(|&key| key <= time).saturating_sub(1);
            let j = (i + 1).min(t.len() - 1);
            let f = if track.linear && i != j {
                ((time - t[i]) / (t[j] - t[i])).clamp(0., 1.)
            } else {
                0.
            };
            let pose = &mut local[track.node];
            match &track.values {
                Values::Position(v) => pose.translation = v[i].lerp(v[j], f),
                Values::Scale(v) => pose.scale = v[i].lerp(v[j], f),
                Values::Rotation(v) => {
                    pose.rotation = v[i]
                        .unit
                        .slerp(v[j].unit, f)
                        .ok_or_else(|| error("invalid rotation"))?
                }
            }
        }
        Ok(local)
    }

    /// Blends two `(clip index, seconds)` samples locally before composing joint matrices.
    ///
    /// Times clamp to each track's endpoints. A blend of zero selects `a`.
    /// Unkeyed channels retain the node's bind transform.
    ///
    /// # Errors
    /// Rejects missing clips, nonfinite times, blend outside `0..=1` and singular poses.
    pub fn pose(
        &self,
        a: (usize, f32),
        b: (usize, f32),
        blend: f32,
    ) -> Result<Vec<Matrix4>, GpuError> {
        self.evaluate(a, b, blend, None)
    }

    /// Blends two clips, solves a two-bone chain and returns a GPU skinning palette.
    ///
    /// Unreachable goals clamp to the permitted bend and swing. A collinear pole
    /// uses the animated elbow or a stable perpendicular. Limits apply to the
    /// fully solved pose before mixing it with the original animation.
    ///
    /// # Errors
    /// Returns [`Self::pose`] errors and rejects invalid controls, missing or
    /// nonadjacent joints, degenerate bones and nonuniform or nonpositive chain scales.
    pub fn pose_ik(
        &self,
        a: (usize, f32),
        b: (usize, f32),
        blend: f32,
        ik: TwoBoneIk,
    ) -> Result<Vec<Matrix4>, GpuError> {
        self.evaluate(a, b, blend, Some(ik))
    }

    fn evaluate(
        &self,
        a: (usize, f32),
        b: (usize, f32),
        blend: f32,
        ik: Option<TwoBoneIk>,
    ) -> Result<Vec<Matrix4>, GpuError> {
        if !(0.0..=1.).contains(&blend) {
            return Err(error("invalid blend"));
        }
        let (mut a, b) = (self.sample(a)?, self.sample(b)?);
        for &i in &self.order {
            a[i] = Transform3 {
                translation: a[i].translation.lerp(b[i].translation, blend),
                rotation: a[i]
                    .rotation
                    .slerp(b[i].rotation, blend)
                    .ok_or_else(|| error("invalid blend rotation"))?,
                scale: a[i].scale.lerp(b[i].scale, blend),
            };
        }
        if let Some(controls) = ik {
            controls.solve(self, &mut a)?;
        }
        let mut world = vec![Matrix4::IDENTITY; self.rest.len()];
        for &i in &self.order {
            let local = a[i].to_affine().to_matrix4();
            world[i] = self.parents[i].map_or(local, |parent| world[parent] * local);
        }
        self.joints
            .iter()
            .zip(&self.inverse)
            .map(|(&i, &bind)| {
                let m = world[i] * bind;
                if !m.is_finite() || m.try_inverse().is_none() {
                    return Err(error("singular joint transform"));
                }
                Ok(m)
            })
            .collect()
    }
}
