//! PCM sources and block-based stereo mixing at the engine sample rate.
use crate::SAMPLE_RATE;
use std::{
    io::{self, ErrorKind, Read, Write},
    sync::Arc,
};

type Frame = [f32; 2];
fn valid(frame: &Frame) -> bool {
    frame.iter().all(|v| (-1.0..=1.0).contains(v))
}
fn invalid() -> io::Error {
    ErrorKind::InvalidData.into()
}

/// Shared, immutable audio. Each playback has an independent cursor.
#[derive(Clone, Debug)]
pub struct Sample {
    frames: Arc<[Frame]>,
    rate: u32,
}

impl Sample {
    /// Accepts nonempty 48 kHz stereo frames with channels in `[-1,1]`.
    pub fn new(frames: Vec<Frame>) -> Option<Self> {
        (!frames.is_empty() && frames.iter().all(valid)).then(|| Self {
            frames: frames.into(),
            rate: SAMPLE_RATE,
        })
    }

    /// Imports a RIFF/WAVE PCM16 mono or stereo sample at 8–192 kHz.
    ///
    /// # Errors
    /// Rejects malformed or empty data, headers over 1 MiB and source frame
    /// counts over `limit` before allocating the sample. Propagates read errors.
    pub fn wav(mut reader: impl Read, limit: usize) -> io::Result<Self> {
        let mut wav = Wav::open(&mut reader)?;
        if wav.remaining > limit {
            return Err(invalid());
        }
        let mut frames = Vec::new();
        frames
            .try_reserve_exact(wav.remaining)
            .map_err(io::Error::other)?;
        while wav.remaining > 0 {
            frames.push(wav.read(&mut reader)?);
        }
        Ok(Self {
            frames: frames.into(),
            rate: wav.rate,
        })
    }
}

struct Wav {
    remaining: usize,
    rate: u32,
    width: usize,
}
fn bytes<const N: usize>(r: &mut impl Read) -> io::Result<[u8; N]> {
    let mut b = [0; N];
    r.read_exact(&mut b)?;
    Ok(b)
}
impl Wav {
    fn open(r: &mut impl Read) -> io::Result<Self> {
        if &bytes::<4>(r)? != b"RIFF" {
            return Err(invalid());
        }
        let mut left = u32::from_le_bytes(bytes(r)?)
            .checked_sub(4)
            .ok_or_else(invalid)?;
        if &bytes::<4>(r)? != b"WAVE" {
            return Err(invalid());
        }
        let mut format = None;
        let mut budget = 1024_u32 * 1024 - 12;
        loop {
            left = left.checked_sub(8).ok_or_else(invalid)?;
            budget = budget.checked_sub(8).ok_or_else(invalid)?;
            let tag = bytes::<4>(r)?;
            let len = u32::from_le_bytes(bytes(r)?);
            let padded = len.checked_add(len % 2).ok_or_else(invalid)?;
            left = left.checked_sub(padded).ok_or_else(invalid)?;
            if &tag == b"data" {
                let (rate, width) = format.ok_or_else(invalid)?;
                if len == 0 || len % width != 0 {
                    return Err(invalid());
                }
                return Ok(Self {
                    rate,
                    width: width as usize,
                    remaining: (len / width) as usize,
                });
            }
            budget = budget.checked_sub(padded).ok_or_else(invalid)?;
            let mut skip = padded;
            if &tag == b"fmt " {
                if len < 16 || format.is_some() {
                    return Err(invalid());
                }
                let codec = u16::from_le_bytes(bytes(r)?);
                let channels = u16::from_le_bytes(bytes(r)?);
                let rate = u32::from_le_bytes(bytes(r)?);
                let throughput = u32::from_le_bytes(bytes(r)?);
                let width = u16::from_le_bytes(bytes(r)?);
                let bits = u16::from_le_bytes(bytes(r)?);
                if codec != 1
                    || !(1..=2).contains(&channels)
                    || bits != 16
                    || width != channels * 2
                    || !(8000..=192000).contains(&rate)
                    || throughput != rate * u32::from(width)
                {
                    return Err(invalid());
                }
                format = Some((rate, u32::from(width)));
                skip -= 16;
            }
            let n = u64::from(skip);
            if io::copy(&mut r.take(n), &mut io::sink())? != n {
                return Err(ErrorKind::UnexpectedEof.into());
            }
        }
    }
    fn read(&mut self, r: &mut impl Read) -> io::Result<Frame> {
        let left = f32::from(i16::from_le_bytes(bytes(r)?)) / 32768.;
        let right = if self.width == 4 {
            f32::from(i16::from_le_bytes(bytes(r)?)) / 32768.
        } else {
            left
        };
        self.remaining -= 1;
        Ok([left, right])
    }
}

/// Writes 48 kHz stereo PCM16, clipping finite channel values to full scale.
///
/// # Errors
/// Rejects empty, nonfinite or oversized input and propagates writer errors.
pub fn write_wav(mut writer: impl Write, frames: &[Frame]) -> io::Result<()> {
    let size = u32::try_from(frames.len())
        .ok()
        .and_then(|n| n.checked_mul(4))
        .filter(|n| *n > 0 && *n <= u32::MAX - 36)
        .ok_or(ErrorKind::InvalidInput)?;
    if frames.iter().flatten().any(|v| !v.is_finite()) {
        return Err(ErrorKind::InvalidInput.into());
    }
    writer.write_all(b"RIFF")?;
    writer.write_all(&(36 + size).to_le_bytes())?;
    writer.write_all(b"WAVEfmt \x10\0\0\0\x01\0\x02\0")?;
    writer.write_all(&SAMPLE_RATE.to_le_bytes())?;
    writer.write_all(&(4 * SAMPLE_RATE).to_le_bytes())?;
    writer.write_all(b"\x04\0\x10\0data")?;
    writer.write_all(&size.to_le_bytes())?;
    for channel in frames.iter().flatten() {
        writer.write_all(&((*channel * 32768.).round() as i16).to_le_bytes())?;
    }
    Ok(())
}

/// World-space listener. The default faces with positive X to the right.
#[derive(Clone, Copy, Debug)]
pub struct Listener {
    /// Ear midpoint in world units.
    pub position: [f32; 3],
    /// Nonzero direction from left ear to right ear.
    pub right: [f32; 3],
}
impl Default for Listener {
    fn default() -> Self {
        Self {
            position: [0.; 3],
            right: [1., 0., 0.],
        }
    }
}

/// Point source with inverse-distance amplitude outside its reference radius.
#[derive(Clone, Copy, Debug)]
pub struct Emitter {
    /// Position in listener world units.
    pub position: [f32; 3],
    /// Positive radius inside which distance gain stays at unity.
    pub reference: f32,
}
impl Emitter {
    fn valid(self) -> bool {
        self.reference.is_finite()
            && self.reference > 0.
            && self.position.into_iter().all(f32::is_finite)
    }
    fn gains(self, ear: Listener) -> Frame {
        let delta: [f64; 3] =
            std::array::from_fn(|i| f64::from(self.position[i]) - f64::from(ear.position[i]));
        let distance = delta[0].hypot(delta[1]).hypot(delta[2]);
        let pan = if distance == 0. {
            0.
        } else {
            (delta
                .into_iter()
                .zip(ear.right)
                .map(|(x, r)| x * f64::from(r))
                .sum::<f64>()
                / distance)
                .clamp(-1., 1.)
        };
        let gain = f64::from(self.reference) / distance.max(f64::from(self.reference));
        [1. - pan, 1. + pan].map(|power| (gain * (power * 0.5).sqrt()) as f32)
    }
}

enum Source {
    Resident(Sample, usize),
    Stream(Wav, Box<dyn Read + Send>),
}
impl Source {
    fn next(&mut self) -> io::Result<Option<Frame>> {
        match self {
            Self::Resident(s, i) => {
                let item = s.frames.get(*i).copied();
                *i += usize::from(item.is_some());
                Ok(item)
            }
            Self::Stream(w, r) => {
                if w.remaining == 0 {
                    Ok(None)
                } else {
                    w.read(r).map(Some)
                }
            }
        }
    }
}

/// Playback identity scoped to one mixer. Stopped IDs are never recycled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VoiceId(u64);
struct Voice {
    id: VoiceId,
    bus: usize,
    emitter: Option<Emitter>,
    source: Source,
    rate: u32,
    phase: u32,
    current: Option<Frame>,
    next: Option<Frame>,
}
impl Voice {
    fn mix(&mut self, out: &mut [Frame], gain: f32, ear: Listener) -> io::Result<bool> {
        let spatial = self.emitter.map(|e| e.gains(ear));
        for frame in out {
            if self.current.is_none() {
                self.current = self.source.next()?;
                self.next = self.source.next()?;
            }
            let Some(a) = self.current else {
                return Ok(false);
            };
            let b = self.next.unwrap_or(a);
            let t = self.phase as f32 / SAMPLE_RATE as f32;
            let mut sample = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
            if let Some(g) = spatial {
                let mono = (sample[0] + sample[1]) * 0.5;
                sample = g.map(|v| v * mono);
            }
            frame[0] += gain * sample[0];
            frame[1] += gain * sample[1];
            // Integer phase keeps the cursor independent of output block boundaries.
            self.phase += self.rate;
            while self.phase >= SAMPLE_RATE {
                self.phase -= SAMPLE_RATE;
                self.current = self.next.take();
                if self.current.is_none() {
                    return Ok(false);
                }
                self.next = self.source.next()?;
            }
        }
        Ok(true)
    }
}

/// Bounded stereo voices routed through independent gain buses.
///
/// ```
/// use vonk_audio::{Sample, StereoMixer};
/// let mut mix = StereoMixer::new(4, 2);
/// let click = Sample::new(vec![[0.5, -0.5]]).unwrap();
/// mix.play(&click, 1, None).unwrap();
/// let mut out = [[0.; 2]; 2];
/// mix.render(&mut out)?;
/// assert_eq!(out, [[0.5,-0.5],[0.,0.]]);
/// # Ok::<(),std::io::Error>(())
/// ```
pub struct StereoMixer {
    voices: Vec<Voice>,
    limit: usize,
    buses: Vec<f32>,
    ear: Listener,
    serial: u64,
}
impl StereoMixer {
    /// Reserves `capacity` simultaneous voices and `buses` unity-gain routes.
    pub fn new(capacity: usize, buses: usize) -> Self {
        Self {
            voices: Vec::with_capacity(capacity),
            limit: capacity,
            buses: vec![1.; buses],
            ear: Listener::default(),
            serial: 0,
        }
    }
    /// Applies a finite position and normalizes a nonzero right axis, rejecting invalid poses.
    pub fn set_listener(&mut self, mut ear: Listener) -> bool {
        let [x, y, z] = ear.right.map(f64::from);
        let length = x.hypot(y).hypot(z);
        if !ear.position.into_iter().all(f32::is_finite) || !length.is_finite() || length == 0. {
            return false;
        }
        ear.right = ear.right.map(|v| (f64::from(v) / length) as f32);
        self.ear = ear;
        true
    }
    /// Sets a bus gain in `[0,1]`. Muted voices keep advancing.
    pub fn set_bus(&mut self, bus: usize, gain: f32) -> bool {
        if let Some(slot) = self.buses.get_mut(bus)
            && (0.0..=1.0).contains(&gain)
        {
            *slot = gain;
            true
        } else {
            false
        }
    }
    fn accepts(&self, bus: usize, emitter: Option<Emitter>) -> bool {
        self.voices.len() < self.limit
            && self.serial < u64::MAX
            && bus < self.buses.len()
            && emitter.is_none_or(Emitter::valid)
    }
    fn start(
        &mut self,
        source: Source,
        rate: u32,
        bus: usize,
        emitter: Option<Emitter>,
    ) -> VoiceId {
        self.serial += 1;
        let id = VoiceId(self.serial);
        self.voices.push(Voice {
            id,
            source,
            rate,
            bus,
            emitter,
            phase: 0,
            current: None,
            next: None,
        });
        id
    }
    /// Starts a sample or returns `None` for an invalid route, emitter or exhausted pool.
    /// `None` for the emitter preserves stereo; spatial placement downmixes to mono.
    pub fn play(
        &mut self,
        sample: &Sample,
        bus: usize,
        emitter: Option<Emitter>,
    ) -> Option<VoiceId> {
        self.accepts(bus, emitter).then(|| {
            self.start(
                Source::Resident(sample.clone(), 0),
                sample.rate,
                bus,
                emitter,
            )
        })
    }
    /// Reads the WAV header now and pulls PCM during rendering with one frame of lookahead.
    /// Use a buffered reader for files. Blocking readers can stall rendering.
    ///
    /// # Errors
    /// Rejects unsupported headers, invalid routes or emitters and exhausted capacity.
    pub fn stream(
        &mut self,
        mut reader: impl Read + Send + 'static,
        bus: usize,
        emitter: Option<Emitter>,
    ) -> io::Result<VoiceId> {
        if !self.accepts(bus, emitter) {
            return Err(ErrorKind::InvalidInput.into());
        }
        let wav = Wav::open(&mut reader)?;
        let rate = wav.rate;
        Ok(self.start(Source::Stream(wav, Box::new(reader)), rate, bus, emitter))
    }
    /// Moves a live voice or restores stereo playback with `None`.
    pub fn place(&mut self, id: VoiceId, emitter: Option<Emitter>) -> bool {
        if let Some(v) = self.voices.iter_mut().find(|v| v.id == id)
            && emitter.is_none_or(Emitter::valid)
        {
            v.emitter = emitter;
            true
        } else {
            false
        }
    }
    /// Releases an active voice and its reader, returning false for stale IDs.
    pub fn stop(&mut self, id: VoiceId) -> bool {
        let before = self.voices.len();
        self.voices.retain(|v| v.id != id);
        self.voices.len() != before
    }
    /// Overwrites left/right frames at 48 kHz, clipping after summing all voices.
    ///
    /// # Errors
    /// Returns the first reader error after stopping failed streams and mixing
    /// the remaining voices. Output is valid and must not be retried.
    pub fn render(&mut self, out: &mut [Frame]) -> io::Result<()> {
        out.fill([0.; 2]);
        let mut result = Ok(());
        self.voices
            .retain_mut(|v| match v.mix(out, self.buses[v.bus], self.ear) {
                Ok(live) => live,
                Err(e) => {
                    if result.is_ok() {
                        result = Err(e);
                    }
                    false
                }
            });
        for channel in out.iter_mut().flatten() {
            *channel = channel.clamp(-1., 1.);
        }
        result
    }
}
