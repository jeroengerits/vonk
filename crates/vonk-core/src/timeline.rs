//! Millisecond cinematic tracks. Sampling is independent of the playback clock.
//!
//! ```
//! use vonk_core::timeline::{Timeline, Player};
//! let film = Timeline::default();
//! let mut player = Player::default();
//! player.playing = true;
//! player.advance(&film, 250)?;
//! assert_eq!(player.time(), 250);
//! # Ok::<(),std::io::Error>(())
//! ```
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, io};

/// Interpolation from this key to its successor.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Curve {
    /// Keep the earlier value until the next exact key.
    Hold,
    /// Constant speed.
    Linear,
    /// Cubic smoothstep with zero endpoint slopes.
    Smooth,
}

/// A camera property or local transform axis targeting a scene preorder index.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
pub enum Channel {
    /// Camera degrees about Y, including full turns.
    Yaw,
    /// Camera degrees about X.
    Pitch,
    /// Magnification in percent, from 1 through 1600.
    Zoom,
    /// Horizontal offset in hundredths of clip space.
    PanX,
    /// Vertical offset in hundredths of clip space.
    PanY,
    /// Local X translation.
    X(u16),
    /// Local Y translation.
    Y(u16),
    /// Local Z translation.
    Z(u16),
    /// Local X rotation in degrees.
    RotateX(u16),
    /// Local Y rotation in degrees.
    RotateY(u16),
    /// Local Z rotation in degrees.
    RotateZ(u16),
    /// Positive local X scale in percent.
    ScaleX(u16),
    /// Positive local Y scale in percent.
    ScaleY(u16),
    /// Positive local Z scale in percent.
    ScaleZ(u16),
}

/// A scalar sample with its outgoing curve.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Keyframe {
    /// Milliseconds since the start.
    pub time: u32,
    /// Value in the target channel's units.
    pub value: i32,
    /// Interpolation to the next key.
    pub curve: Curve,
}

/// Ordered keys for one channel.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Track {
    /// Property overwritten by this track.
    pub channel: Channel,
    /// Nonempty, strictly increasing times.
    pub keys: Vec<Keyframe>,
}

impl Track {
    /// Samples a validated track, holding both endpoints. Empty tracks return `None`.
    pub fn sample(&self, time: u32) -> Option<f32> {
        let i = self.keys.partition_point(|k| k.time <= time);
        let a = self.keys.get(i.saturating_sub(1))?;
        let Some(b) = self.keys.get(i) else {
            return Some(a.value as f32);
        };
        if time <= a.time || b.time <= a.time {
            return Some(a.value as f32);
        }
        let t = f64::from(time - a.time) / f64::from(b.time - a.time);
        let t = match a.curve {
            Curve::Hold => 0.,
            Curve::Linear => t,
            Curve::Smooth => t * t * (3. - 2. * t),
        };
        Some((f64::from(a.value) * (1. - t) + f64::from(b.value) * t) as f32)
    }
}

/// Named notification emitted when playback crosses a time.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Marker {
    /// Milliseconds since the start.
    pub time: u32,
    /// Caller-defined event name, up to 64 bytes.
    pub name: String,
}

/// Versioned cinematic data, independent of temporary playback state.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Timeline {
    /// Supported format version: 1.
    pub version: u8,
    /// Duration in milliseconds, at most one hour.
    pub duration: u32,
    /// Up to 512 unique channels and 8192 total keys.
    pub tracks: Vec<Track>,
    /// Up to 1024 markers in nondecreasing order; ties retain file order.
    pub markers: Vec<Marker>,
}
impl Default for Timeline {
    fn default() -> Self {
        Self {
            version: 1,
            duration: 4000,
            tracks: vec![],
            markers: vec![],
        }
    }
}
fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.to_owned())
}
impl Timeline {
    /// Checks the timeline independent of scene membership.
    ///
    /// # Errors
    /// Rejects unknown versions, excessive sizes, invalid times, repeated channels,
    /// out-of-range zoom or scale, and invalid marker names.
    pub fn validate(&self) -> io::Result<()> {
        if self.version != 1
            || !(1..=3_600_000).contains(&self.duration)
            || self.tracks.len() > 512
            || self.markers.len() > 1024
        {
            return Err(invalid("invalid timeline version, duration or count"));
        }
        let mut seen = BTreeSet::new();
        let mut count = 0;
        for track in &self.tracks {
            count += track.keys.len();
            if count > 8192
                || track.keys.is_empty()
                || !seen.insert(track.channel)
                || track.keys.windows(2).any(|p| p[0].time >= p[1].time)
            {
                return Err(invalid("invalid key order, count or repeated channel"));
            }
            for k in &track.keys {
                if k.time > self.duration
                    || match track.channel {
                        Channel::Zoom => !(1..=1600).contains(&k.value),
                        Channel::ScaleX(_) | Channel::ScaleY(_) | Channel::ScaleZ(_) => {
                            !(1..=65535).contains(&k.value)
                        }
                        _ => false,
                    }
                {
                    return Err(invalid("key time or value outside range"));
                }
            }
        }
        if self.markers.windows(2).any(|m| m[0].time > m[1].time)
            || self.markers.iter().any(|m| {
                m.time > self.duration
                    || m.name.trim().is_empty()
                    || m.name.len() > 64
                    || m.name.chars().any(char::is_control)
            })
        {
            return Err(invalid("invalid marker time, order or name"));
        }
        Ok(())
    }
    /// Serializes a validated timeline to pretty JSON.
    ///
    /// # Errors
    /// Rejects invalid data or output over two MiB.
    pub fn encode(&self) -> io::Result<Vec<u8>> {
        self.validate()?;
        let b = serde_json::to_vec_pretty(self)?;
        if b.len() > 2 * 1024 * 1024 {
            return Err(invalid("timeline too large"));
        }
        Ok(b)
    }
    /// Loads and validates a version-one JSON timeline.
    ///
    /// # Errors
    /// Rejects documents over two MiB, malformed JSON and invalid timelines.
    pub fn decode(bytes: &[u8]) -> io::Result<Self> {
        if bytes.len() > 2 * 1024 * 1024 {
            return Err(invalid("timeline too large"));
        }
        let result: Self = serde_json::from_slice(bytes)?;
        result.validate()?;
        Ok(result)
    }
}

/// A paused-by-default playhead. Toggle `playing` to pause or resume in place.
#[derive(Default, Debug, Clone)]
pub struct Player {
    /// Advance when true. A one-shot pauses at the end.
    pub playing: bool,
    /// Wrap to zero after the last marker.
    pub looping: bool,
    time: u32,
    started: bool,
}
impl Player {
    /// Current position in milliseconds.
    pub fn time(&self) -> u32 {
        self.time
    }
    /// Scrubs silently, clamping to the end and preserving play/pause state.
    pub fn seek(&mut self, film: &Timeline, time: u32) {
        self.time = time.min(film.duration);
        self.started = true;
    }
    /// Pauses and rewinds, arming the initial markers for the next positive advance.
    pub fn stop(&mut self) {
        self.time = 0;
        self.started = false;
        self.playing = false;
    }
    /// Returns markers crossed in `(previous, current]`, plus time zero on start and wrap.
    ///
    /// # Errors
    /// Invalid timelines, stale positions and over 64 wraps per update leave the clock intact.
    pub fn advance<'a>(&mut self, film: &'a Timeline, elapsed: u32) -> io::Result<Vec<&'a str>> {
        film.validate()?;
        if self.time > film.duration {
            return Err(invalid("seek after shortening a timeline"));
        }
        let mut events = vec![];
        if !self.playing || elapsed == 0 {
            return Ok(events);
        }
        let end = u64::from(self.time) + u64::from(elapsed);
        let wraps = if self.looping {
            end / u64::from(film.duration)
        } else {
            0
        };
        if wraps > 64 {
            return Err(invalid("too many loops in one update"));
        }
        let finish = if self.looping {
            (end % u64::from(film.duration)) as u32
        } else {
            end.min(u64::from(film.duration)) as u32
        };
        for pass in 0..=wraps {
            let until = if pass == wraps { finish } else { film.duration };
            for marker in &film.markers {
                if marker.time <= until && (pass > 0 || !self.started || marker.time > self.time) {
                    events.push(marker.name.as_str());
                }
            }
        }
        self.started = true;
        self.time = finish;
        if !self.looping && finish == film.duration {
            self.playing = false;
        }
        Ok(events)
    }
}
