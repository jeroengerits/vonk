use super::{Button, Editor, Event, Key, Result, storage};
use std::{io, path::PathBuf};
use vonk_core::input::Input;

const ACTIONS: [Key; 6] = [
    Key::Left,
    Key::Right,
    Key::Up,
    Key::Down,
    Key::Space,
    Key::R,
];
pub const NAMES: [&str; 6] = ["LEFT", "RIGHT", "UP", "DOWN", "RUN", "RESET"];
const LIMIT: u64 = 4096;

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    version: u8,
    pub buttons: [Button; 6],
    pub alternate: [Option<Button>; 6],
}

impl Default for Profile {
    fn default() -> Self {
        Self {
            version: 2,
            buttons: ACTIONS.map(Button::Key),
            alternate: [None; 6],
        }
    }
}

fn reserved(button: Button) -> bool {
    matches!(
        button,
        Button::Key(Key::Escape | Key::Enter | Key::P) | Button::Mouse(0 | 1)
    )
}

impl Profile {
    fn decode(bytes: Option<&[u8]>) -> Result<Self> {
        let Some(bytes) = bytes else {
            return Ok(Self::default());
        };
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Legacy {
            version: u8,
            buttons: [Button; 6],
        }
        let profile = if let Ok(old) = serde_json::from_slice::<Legacy>(bytes) {
            if old.version != 1 {
                return Err("unsupported control profile".into());
            }
            Self {
                buttons: old.buttons,
                ..Self::default()
            }
        } else {
            serde_json::from_slice::<Self>(bytes)?
        };
        profile.validate()?;
        Ok(profile)
    }

    fn validate(&self) -> Result<()> {
        if self.version != 2 {
            return Err("unsupported control profile".into());
        }
        let mut seen = std::collections::BTreeSet::new();
        for b in self
            .buttons
            .into_iter()
            .chain(self.alternate.into_iter().flatten())
        {
            if reserved(b)
                || matches!(b, Button::Axis(_, 6.., _) | Button::Axis(_, 4..=5, false))
                || !seen.insert(b)
            {
                return Err("invalid control bindings".into());
            }
        }
        Ok(())
    }

    fn binding(&self, slot: usize) -> Option<Button> {
        if slot < 6 {
            Some(self.buttons[slot])
        } else {
            self.alternate[slot - 6]
        }
    }

    fn assign(&mut self, slot: usize, b: Option<Button>) -> Result<()> {
        if slot < 6 {
            self.buttons[slot] = b
                .or_else(|| self.alternate[slot].take())
                .ok_or("cannot remove the only binding")?;
        } else {
            self.alternate[slot - 6] = b;
        }
        Ok(())
    }

    pub fn mappings(&self) -> Input<Key> {
        let mut input = Input::new(64);
        for (button, action) in self.buttons.into_iter().zip(ACTIONS) {
            input.bind(button, action);
        }
        for (button, action) in self.alternate.into_iter().zip(ACTIONS) {
            if let Some(b) = button {
                input.bind(b, action);
            }
        }
        input
    }

    pub fn label(&self, slot: usize) -> String {
        let Some(button) = self.binding(slot) else {
            return "ADD".into();
        };
        match button {
            Button::Key(k) => format!("{k:?}").to_ascii_uppercase(),
            Button::Mouse(n) => format!("MOUSE {n}"),
            Button::Controller(id, n) => format!("PAD {id} B{n}"),
            Button::Axis(id, n, positive) => {
                format!("PAD {id} A{n}{}", if positive { "+" } else { "-" })
            }
        }
    }

    pub fn row(&self, i: usize) -> String {
        format!("{:<6} {}", NAMES[i], self.label(i))
    }
}

pub struct Panel {
    pub profile: Profile,
    pub capture: Option<usize>,
    pub message: String,
    conflict: Option<Button>,
    released: bool,
    disk: Option<Vec<u8>>,
}

fn path(editor: &Editor) -> PathBuf {
    editor.path.with_extension("controls.json")
}

impl Panel {
    pub fn open(editor: &Editor) -> Result<Self> {
        let disk = storage::read(&path(editor), LIMIT)?;
        let (profile, message) = match Profile::decode(disk.as_deref()) {
            Ok(profile) => (profile, "SELECT A PRIMARY OR ALTERNATE BINDING"),
            Err(_) => (
                Profile::default(),
                "INVALID FILE - USING DEFAULTS. SAVE TO REPAIR",
            ),
        };
        Ok(Self {
            profile,
            capture: None,
            conflict: None,
            released: false,
            disk,
            message: message.into(),
        })
    }

    pub fn event(&mut self, editor: &Editor, event: Event, (x, y): (i32, i32)) -> Result<bool> {
        if matches!(
            event,
            Event::Focus(false) | Event::Button(Button::Key(Key::Escape), true)
        ) {
            let close = self.capture.is_none() && !matches!(event, Event::Focus(false));
            self.capture = None;
            self.conflict = None;
            self.message = "CAPTURE CANCELLED".into();
            return Ok(close);
        }
        if let Some(i) = self.capture {
            let Event::Button(button, down) = event else {
                return Ok(false);
            };
            if !down {
                if self.conflict == Some(button) {
                    self.released = true;
                }
                return Ok(false);
            }
            if reserved(button) {
                self.conflict = None;
                self.message = "RESERVED - CHOOSE ANOTHER BUTTON OR ESC TO CANCEL".into();
                return Err("RESERVED BUTTON - CHOOSE ANOTHER".into());
            }
            let mut candidate = self.profile.clone();
            if let Some(other) = (0..12).find(|&j| j != i && candidate.binding(j) == Some(button)) {
                if other % 6 == i % 6 {
                    self.conflict = None;
                    self.message = "ALREADY BOUND TO THIS ACTION".into();
                    return Ok(false);
                }
                let old = candidate.binding(i);
                if old.is_none() && other < 6 && candidate.alternate[other].is_none() {
                    self.conflict = None;
                    self.message = "ONLY BINDING - SWAP PRIMARY OR ADD AN ALTERNATE FIRST".into();
                    return Ok(false);
                }
                if self.conflict != Some(button) || !self.released {
                    self.conflict = Some(button);
                    self.released = false;
                    self.message = format!(
                        "USED BY {} - RELEASE AND REPEAT TO {}",
                        NAMES[other % 6],
                        if old.is_some() { "SWAP" } else { "MOVE" }
                    );
                    return Ok(false);
                }
                candidate.assign(other, old)?;
            }
            candidate.assign(i, Some(button))?;
            candidate.validate()?;
            self.profile = candidate;
            self.capture = None;
            self.conflict = None;
            self.message = "CHANGED - SAVE TO APPLY".into();
            return Ok(false);
        }
        if !matches!(event, Event::Button(Button::Mouse(1), true)) {
            return Ok(false);
        }
        if (96..456).contains(&y) && (y - 96) % 60 < 48 {
            let row = (y - 96).unsigned_abs() as usize / 60;
            let slot = match x {
                300..564 => row,
                576..840 => row + 6,
                852..960 if self.profile.alternate[row].is_some() => {
                    self.profile.alternate[row] = None;
                    self.message = "ALTERNATE CLEARED - SAVE TO APPLY".into();
                    return Ok(false);
                }
                _ => return Ok(false),
            };
            self.capture = Some(slot);
            self.message = "PRESS A BUTTON OR MOVE A STICK OR TRIGGER".into();
        } else if (520..568).contains(&y) {
            if (300..532).contains(&x) {
                let path = path(editor);
                self.profile.validate()?;
                let bytes = serde_json::to_vec_pretty(&self.profile)?;
                storage::update(&path, || {
                    if storage::read(&path, LIMIT)? != self.disk {
                        return Err(io::Error::other(
                            "bindings changed on disk; reopen controls",
                        ));
                    }
                    Ok(Some(bytes))
                })?;
                return Ok(true);
            }
            if (572..804).contains(&x) {
                self.profile = Profile::default();
                self.message = "DEFAULTS RESTORED - SAVE TO APPLY".into();
            }
        }
        Ok(false)
    }
}
