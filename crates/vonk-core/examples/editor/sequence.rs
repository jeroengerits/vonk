use super::{ACTIVE, Button, Camera, Canvas, Editor, Event, Font, GOLD, Key, MINT, Result, WHITE};
use crate::state::binding;
use vonk_core::timeline::{Channel, Curve, Keyframe, Marker, Player, Timeline, Track};

const LABELS: [&str; 14] = [
    "YAW", "PITCH", "ZOOM %", "PAN X", "PAN Y", "MOVE X", "MOVE Y", "MOVE Z", "TURN X", "TURN Y",
    "TURN Z", "SIZE X", "SIZE Y", "SIZE Z",
];

pub(super) fn camera(film: &Timeline, time: u32) -> Camera {
    let mut camera = Camera::default();
    for t in &film.tracks {
        let Some(v) = t.sample(time) else { continue };
        match t.channel {
            Channel::Yaw => camera.yaw = v,
            Channel::Pitch => camera.pitch = v,
            Channel::Zoom => camera.zoom = v / 100.,
            Channel::PanX => camera.pan[0] = v / 100.,
            Channel::PanY => camera.pan[1] = v / 100.,
            _ => {}
        }
    }
    camera
}

#[derive(Default)]
pub struct Panel {
    pub player: Player,
    channel: usize,
    node: usize,
    scrubbing: bool,
    cue: String,
}

impl Panel {
    fn target(&self) -> Channel {
        use Channel::{
            PanX, PanY, Pitch, RotateX, RotateY, RotateZ, ScaleX, ScaleY, ScaleZ, X, Y, Yaw, Z,
            Zoom,
        };
        let i = self.node as u16;
        [
            Yaw,
            Pitch,
            Zoom,
            PanX,
            PanY,
            X(i),
            Y(i),
            Z(i),
            RotateX(i),
            RotateY(i),
            RotateZ(i),
            ScaleX(i),
            ScaleY(i),
            ScaleZ(i),
        ][self.channel]
    }

    fn key(&self, e: &Editor, film: &Timeline) -> Result<Keyframe> {
        let channel = self.target();
        let time = self.player.time();
        let track = film.tracks.iter().find(|t| t.channel == channel);
        if let Some(key) = track.and_then(|t| t.keys.iter().find(|k| k.time == time)) {
            return Ok(*key);
        }
        let value = if let Some(sample) = track.and_then(|t| t.sample(time)) {
            sample.round() as i32
        } else if let Some((node, field)) = binding(channel) {
            let model = e.local_fields(node)?;
            i32::try_from(model[field])?
        } else {
            [-27, -25, 100, 0, 0][self.channel]
        };
        Ok(Keyframe {
            time,
            value,
            curve: Curve::Smooth,
        })
    }

    pub fn tick(&mut self, e: &Editor, elapsed: u32) -> Result<bool> {
        if !self.player.playing {
            return Ok(false);
        }
        let empty = Timeline::default();
        let film = e.timeline().unwrap_or(&empty);
        let cues = self.player.advance(film, elapsed)?;
        if !cues.is_empty() {
            self.cue = cues.join(" / ");
        }
        Ok(true)
    }

    fn scrub(&mut self, film: &Timeline, x: i32) {
        let t = (x.clamp(264, 808) - 264).unsigned_abs();
        self.player.playing = false;
        self.player.seek(film, t * film.duration / 544);
        self.cue.clear();
    }

    pub fn event(&mut self, e: &mut Editor, event: Event, (x, y): (i32, i32)) -> Result<bool> {
        let mut film = e.timeline().cloned().unwrap_or_default();
        let time = self.player.time();
        let action = match event {
            Event::Quit => return e.event(event),
            Event::Focus(false) => {
                self.player.playing = false;
                self.scrubbing = false;
                return e.event(event);
            }
            Event::Pointer(..) if self.scrubbing && x >= 0 => {
                self.scrub(&film, x);
                return Ok(false);
            }
            Event::Button(Button::Mouse(1), false) => {
                self.scrubbing = false;
                return Ok(false);
            }
            Event::Button(Button::Mouse(1), true) => {
                if (624..1088).contains(&x) && (12..48).contains(&y) {
                    return self.event(
                        e,
                        Event::Button(
                            Button::Key(
                                [Key::Q, Key::W, Key::S, Key::L]
                                    [(x - 624).unsigned_abs() as usize / 116],
                            ),
                            true,
                        ),
                        (x, y),
                    );
                }
                if (256..816).contains(&x) && (552..604).contains(&y) {
                    self.scrubbing = true;
                    self.scrub(&film, x);
                    return Ok(false);
                }
                if (836..1092).contains(&x) && (108..584).contains(&y) {
                    self.channel = (y - 108).unsigned_abs() as usize / 34;
                    return Ok(false);
                }
                if !(12..236).contains(&x) || !(104..584).contains(&y) {
                    return Ok(false);
                }
                (y - 104) / 40
            }
            Event::Button(Button::Key(k), true) => match k {
                Key::Space => 0,
                Key::R => 1,
                Key::Enter => 5,
                Key::Left | Key::Right => {
                    self.player.playing = false;
                    self.player.seek(
                        &film,
                        if k == Key::Left {
                            time.saturating_sub(50)
                        } else {
                            time + 50
                        },
                    );
                    self.cue.clear();
                    return Ok(false);
                }
                Key::Up | Key::Down => {
                    self.channel = (self.channel + if k == Key::Up { 13 } else { 1 }) % 14;
                    return Ok(false);
                }
                Key::Q | Key::W | Key::S | Key::L => {
                    let quit = e.event(event)?;
                    self.node = self.node.min(e.rows().len() - 1);
                    if k != Key::S {
                        let updated = e.timeline().cloned().unwrap_or_default();
                        self.player.playing = false;
                        self.player.seek(&updated, time);
                        self.cue.clear();
                    }
                    return Ok(quit);
                }
                _ => return Ok(false),
            },
            _ => return Ok(false),
        };
        match action {
            0 => {
                if time == film.duration {
                    self.player.stop();
                }
                self.player.playing = !self.player.playing;
            }
            1 => {
                self.player.stop();
                self.cue.clear();
            }
            2 => self.player.looping = !self.player.looping,
            3 | 4 => {
                let count = e.rows().len();
                self.node = (self.node + if action == 3 { count - 1 } else { 1 }) % count;
            }
            5..=9 => {
                self.player.playing = false;
                let channel = self.target();
                let mut key = self.key(e, &film)?;
                match action {
                    6 | 7 => {
                        let step = if matches!(self.channel,0..=4|8..=13) {
                            5
                        } else {
                            1
                        };
                        key.value =
                            key.value
                                .saturating_add(if action == 6 { -step } else { step });
                        if matches!(self.channel, 2 | 11..=13) {
                            key.value = key.value.max(1);
                        }
                    }
                    8 => {
                        key.curve = match key.curve {
                            Curve::Smooth => Curve::Linear,
                            Curve::Linear => Curve::Hold,
                            Curve::Hold => Curve::Smooth,
                        }
                    }
                    _ => {}
                }
                if let Some(track) = film.tracks.iter_mut().find(|t| t.channel == channel) {
                    track.keys.retain(|k| k.time != time);
                    if action != 9 {
                        track.keys.push(key);
                        track.keys.sort_by_key(|k| k.time);
                    }
                    film.tracks.retain(|t| !t.keys.is_empty());
                } else if action != 9 {
                    film.tracks.push(Track {
                        channel,
                        keys: vec![key],
                    });
                } else {
                    return Ok(false);
                }
                e.set_timeline(&film)?;
            }
            10 => {
                self.player.playing = false;
                if let Some(i) = film.markers.iter().position(|m| m.time == time) {
                    film.markers.remove(i);
                } else {
                    film.markers.push(Marker {
                        time,
                        name: format!("Cue {time}"),
                    });
                    film.markers.sort_by_key(|m| m.time);
                }
                e.set_timeline(&film)?;
            }
            11 => {
                let keys = film
                    .tracks
                    .iter()
                    .find(|t| t.channel == self.target())
                    .map(|t| t.keys.as_slice())
                    .unwrap_or_default();
                let next = keys.iter().find(|k| k.time > time).or(keys.first());
                if let Some(k) = next {
                    self.player.playing = false;
                    self.player.seek(&film, k.time);
                    self.cue.clear();
                }
            }
            _ => {}
        }
        Ok(false)
    }

    pub fn draw(&self, ui: &mut Canvas, font: &Font, e: &Editor, status: &str) -> Result<()> {
        let empty = Timeline::default();
        let film = e.timeline().unwrap_or(&empty);
        let key = self.key(e, film)?;
        let text = |ui: &mut Canvas, s: &str, x, y, c| font.draw(ui, s, x, y, 2, c);
        let name = e.rows()[self.node]
            .1
            .chars()
            .take(17)
            .collect::<String>()
            .to_ascii_uppercase();
        text(ui, "SEQUENCE", 20, 77, MINT);
        text(ui, &name, 844, 77, GOLD);
        for (i, s) in [
            if self.player.playing { "PAUSE" } else { "PLAY" },
            "STOP",
            if self.player.looping {
                "LOOP ON"
            } else {
                "LOOP OFF"
            },
            "PREV ENTITY",
            "NEXT ENTITY",
            "ADD KEY",
            "VALUE  -",
            "VALUE  +",
            "CURVE",
            "DELETE KEY",
            "TOGGLE MARK",
            "NEXT KEY",
        ]
        .into_iter()
        .enumerate()
        {
            let y = 104 + i as i32 * 40;
            ui.rect(12, y, 224, 35, ACTIVE);
            text(ui, s, 22, y + 10, if i == 0 { MINT } else { WHITE });
        }
        let mut row = Self {
            node: self.node,
            ..Default::default()
        };
        for (i, s) in LABELS.iter().enumerate() {
            row.channel = i;
            let y = 108 + i as i32 * 34;
            if self.channel == i {
                ui.rect(836, y, 256, 31, ACTIVE);
            }
            text(ui, s, 844, y + 8, if i < 5 { MINT } else { WHITE });
            if let Some(t) = film.tracks.iter().find(|t| t.channel == row.target()) {
                text(
                    ui,
                    &format!("{:>8.1}", t.sample(key.time).unwrap_or_default()),
                    979,
                    y + 8,
                    GOLD,
                );
            }
        }
        let pos = |t: u32| 264 + (t * 544 / film.duration) as i32;
        ui.rect(264, 573, 545, 3, ACTIVE);
        for m in &film.markers {
            ui.rect(pos(m.time), 557, 3, 10, GOLD);
        }
        if let Some(t) = film.tracks.iter().find(|t| t.channel == self.target()) {
            for k in &t.keys {
                ui.diamond(pos(k.time), 574, 6, MINT);
            }
        }
        ui.rect(pos(key.time) - 1, 554, 3, 38, WHITE);
        text(
            ui,
            &format!("{} / {} MS", key.time, film.duration),
            14,
            607,
            MINT,
        );
        text(
            ui,
            &format!("{}  {}  {:?}", LABELS[self.channel], key.value, key.curve)
                .to_ascii_uppercase(),
            280,
            607,
            WHITE,
        );
        let msg = if self.cue.is_empty() {
            status
        } else {
            &self.cue
        };
        text(
            ui,
            &msg.chars()
                .take(30)
                .collect::<String>()
                .to_ascii_uppercase(),
            715,
            607,
            GOLD,
        );
        Ok(())
    }
}
