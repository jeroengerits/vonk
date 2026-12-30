use super::{Editor, Result};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Label,
    Button,
    Slider,
    Text,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Label => "LABEL",
            Self::Button => "BUTTON",
            Self::Slider => "SLIDER",
            Self::Text => "TEXT",
        }
    }
}

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Flow {
    #[default]
    Free,
    Row,
    Column,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Item {
    pub kind: Kind,
    pub text: String,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub value: i32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event: Option<String>,
}

impl Item {
    pub fn new(kind: Kind, x: i32, y: i32) -> Self {
        Self {
            kind,
            text: kind.name().into(),
            x: x.clamp(0, 400),
            y: y.clamp(0, 440),
            width: 160,
            height: 40,
            value: 50,
            event: None,
        }
    }
}

#[derive(Clone, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Layout {
    pub flow: Flow,
    pub items: Vec<Item>,
}

impl Layout {
    pub fn widget(&self, i: usize) -> Result<vonk_core::ui::widgets::Ui> {
        use vonk_core::ui::widgets::{Ui, Widget};
        let item = &self.items[i];
        let widget = match item.kind {
            Kind::Label => Widget::Label(item.text.clone()),
            Kind::Button => Widget::Button(i as u32, item.text.clone()),
            Kind::Slider => Widget::Slider(i as u32, item.text.clone(), 0, 100, item.value),
            Kind::Text => Widget::Text(i as u32, item.text.clone(), 32),
        };
        let [_, _, w, h] = self.bounds(i);
        let mut ui = Ui::new(widget).ok_or("invalid UI widget")?;
        ui.layout(w, h);
        Ok(ui)
    }

    pub fn validate(&self) -> Result<()> {
        if self.items.len() > 8 {
            return Err("UI supports eight widgets".into());
        }
        for item in &self.items {
            if item.event.as_ref().is_some_and(|s| {
                item.kind == Kind::Label
                    || s.trim().is_empty()
                    || s.len() > 64
                    || s.chars().any(char::is_control)
            }) {
                return Err("invalid widget event".into());
            }
            if !(48..=560).contains(&item.width)
                || !(32..=480).contains(&item.height)
                || !(0..=560 - item.width).contains(&item.x)
                || !(0..=480 - item.height).contains(&item.y)
                || !(0..=100).contains(&item.value)
                || item.text.chars().count() > 32
                || item.text.chars().any(char::is_control)
            {
                return Err("invalid UI bounds, text or slider value".into());
            }
        }
        Ok(())
    }

    pub fn bounds(&self, index: usize) -> [i32; 4] {
        let item = &self.items[index];
        let slot = |length: i32| {
            let n = self.items.len() as i32;
            let i = index as i32;
            let start = (length + 8) * i / n;
            (start, (length + 8) * (i + 1) / n - start - 8)
        };
        match self.flow {
            Flow::Free => [item.x, item.y, item.width, item.height],
            Flow::Row => {
                let (x, w) = slot(560);
                [x, 0, w, item.height]
            }
            Flow::Column => {
                let (y, h) = slot(480);
                [0, y, item.width, h]
            }
        }
    }
}

impl Editor {
    pub fn layout(&self) -> Layout {
        self.scene
            .world
            .get::<Layout>(self.scene.entities[0])
            .cloned()
            .unwrap_or_default()
    }

    pub fn set_layout(&mut self, layout: &Layout) -> Result<()> {
        layout.validate()?;
        let mut after = self.scene.document.nodes[0].components.clone();
        if layout == &Layout::default() {
            after.remove("ui");
        } else {
            after.insert("ui".into(), serde_json::to_value(layout)?);
        }
        self.replace_at(0, after)
    }
}
