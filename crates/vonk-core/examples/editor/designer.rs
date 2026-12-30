use super::{ACTIVE, GOLD, MINT, MUTED, WHITE, properties};
use crate::state::{
    Editor, Result,
    layout::{Flow, Item, Kind, Layout},
};
use vonk_core::{
    input::{Button, Key},
    render::{Canvas, Color},
    text::Font,
    window::{Event, UiEvent},
};

const KINDS: [Kind; 4] = [Kind::Label, Kind::Button, Kind::Slider, Kind::Text];
const FLOWS: [Flow; 3] = [Flow::Free, Flow::Row, Flow::Column];
const X: i32 = 256;
const Y: i32 = 100;

#[derive(Default)]
pub(super) struct Panel {
    selected: Option<usize>,
    placing: Option<Kind>,
    drag: Option<(i32, i32, Item)>,
    caption: Option<String>,
}

pub(super) fn widgets(
    layout: &Layout,
    canvas: &mut Canvas,
    font: &Font,
    selection: Option<usize>,
) -> Result<()> {
    for i in 0..layout.items.len() {
        let [x, y, w, h] = layout.bounds(i);
        let ui = layout.widget(i)?;
        properties::paint(&ui, canvas, font, X + x, Y + y);
        if selection == Some(i) {
            for edge in [0, h - 2] {
                canvas.rect(X + x, Y + y + edge, w.unsigned_abs(), 2, GOLD);
            }
            for edge in [0, w - 2] {
                canvas.rect(X + x + edge, Y + y, 2, h.unsigned_abs(), GOLD);
            }
        }
    }
    Ok(())
}

impl Panel {
    pub fn text(&mut self, e: &Editor, event: &UiEvent) {
        if let UiEvent::Tab(back) = event
            && self.caption.is_none()
            && self.drag.is_none()
        {
            let count = e.layout().items.len();
            if count > 0 {
                self.placing = None;
                self.selected = Some(match (self.selected, back) {
                    (Some(i), true) => (i + count - 1) % count,
                    (Some(i), false) => (i + 1) % count,
                    (None, true) => count - 1,
                    (None, false) => 0,
                });
            }
        }
        if let Some(s) = &mut self.caption {
            match event {
                UiEvent::Text(input) => {
                    let left = 32 - s.chars().count();
                    s.extend(input.chars().filter(|ch| !ch.is_control()).take(left));
                }
                UiEvent::Backspace => {
                    s.pop();
                }
                _ => {}
            }
        }
    }

    fn preview(&self, e: &Editor) -> Layout {
        let mut layout = e.layout();
        if let Some(item) = self.selected.and_then(|i| layout.items.get_mut(i)) {
            if let Some((_, _, draft)) = &self.drag {
                item.clone_from(draft);
            }
            if let Some(s) = &self.caption {
                item.text.clone_from(s);
            }
        }
        layout
    }

    pub fn event(&mut self, e: &mut Editor, event: Event, (x, y): (i32, i32)) -> Result<bool> {
        if matches!(event, Event::Quit | Event::Focus(false)) {
            self.drag = None;
            self.placing = None;
            self.caption = None;
            return e.event(event);
        }
        if matches!(event, Event::Button(Button::Key(Key::Escape), true)) {
            if self.caption.take().is_none()
                && self.drag.take().is_none()
                && self.placing.take().is_none()
            {
                return Ok(true);
            }
            return Ok(false);
        }
        if self.caption.is_some() {
            if matches!(event, Event::Button(Button::Key(Key::Enter), true)) {
                e.set_layout(&self.preview(e))?;
                self.caption = None;
            }
            return Ok(false);
        }
        if let Some((dx, dy, item)) = &mut self.drag {
            if matches!(
                event,
                Event::Pointer(..) | Event::Button(Button::Mouse(1), false)
            ) {
                item.x = x.saturating_sub(*dx).clamp(0, 560 - item.width);
                item.y = y.saturating_sub(*dy).clamp(0, 480 - item.height);
                if matches!(event, Event::Button(_, false)) {
                    let layout = self.preview(e);
                    self.drag = None;
                    e.set_layout(&layout)?;
                }
            }
            return Ok(false);
        }
        if matches!(
            event,
            Event::Button(Button::Key(Key::S | Key::Q | Key::W | Key::L), true)
        ) {
            self.placing = None;
            let quit = e.event(event)?;
            self.selected = self.selected.filter(|&i| i < e.layout().items.len());
            return Ok(quit);
        }
        if !matches!(event, Event::Button(Button::Mouse(1), true)) {
            return Ok(false);
        }
        let mut layout = e.layout();
        if (16..232).contains(&x) {
            for (i, kind) in KINDS.into_iter().enumerate() {
                let top = 84 + 60 * i as i32;
                if (top..top + 44).contains(&y) {
                    self.placing = Some(kind);
                    return Ok(false);
                }
            }
            for (i, flow) in FLOWS.into_iter().enumerate() {
                let top = 344 + 56 * i as i32;
                if (top..top + 44).contains(&y) {
                    layout.flow = flow;
                    e.set_layout(&layout)?;
                    return Ok(false);
                }
            }
        }
        if (X..X + 560).contains(&x) && (Y..Y + 480).contains(&y) {
            if let Some(kind) = self.placing {
                layout.items.push(Item::new(kind, x - X, y - Y));
                e.set_layout(&layout)?;
                self.selected = Some(layout.items.len() - 1);
                self.placing = None;
            } else {
                self.selected = (0..layout.items.len()).rev().find(|&i| {
                    let [a, b, w, h] = layout.bounds(i);
                    (a..a + w).contains(&(x - X)) && (b..b + h).contains(&(y - Y))
                });
                if layout.flow == Flow::Free
                    && let Some(i) = self.selected
                {
                    let item = layout.items[i].clone();
                    self.drag = Some((x - item.x, y - item.y, item));
                }
            }
        } else if (836..1092).contains(&x)
            && let Some(i) = self.selected
        {
            let item = &mut layout.items[i];
            let step = if x < 964 { -1 } else { 1 };
            match y {
                144..188 => self.caption = Some(item.text.clone()),
                224..268 if layout.flow != Flow::Row => {
                    item.width = (item.width + step * 8).clamp(48, 560);
                    item.x = item.x.min(560 - item.width);
                }
                292..336 if layout.flow != Flow::Column => {
                    item.height = (item.height + step * 8).clamp(32, 480);
                    item.y = item.y.min(480 - item.height);
                }
                360..404 if item.kind == Kind::Slider => {
                    item.value = (item.value + step * 5).clamp(0, 100)
                }
                440..484 => {
                    layout.items.remove(i);
                    self.selected = None;
                }
                520..564 if item.kind != Kind::Label => {
                    let mut events = e.root_events();
                    if let Some(current) = &item.event {
                        events.find(|name| *name == current);
                    }
                    item.event = events.next().map(str::to_owned);
                }
                _ => return Ok(false),
            }
            e.set_layout(&layout)?;
        }
        Ok(false)
    }

    pub fn draw(&self, e: &Editor, canvas: &mut Canvas, font: &Font, status: &str) -> Result<()> {
        let layout = self.preview(e);
        let text = |c: &mut Canvas, s: &str, x, y, color| font.draw(c, s, x, y, 2, color);
        text(canvas, "UI DESIGN", 108, 22, WHITE);
        text(
            canvas,
            "Q UNDO   W REDO   S SAVE   L LOAD   ESC BACK",
            400,
            22,
            MINT,
        );
        canvas.rect(X, Y, 560, 480, Color::rgb(20, 28, 38));
        widgets(&layout, canvas, font, self.selected)?;
        for (i, kind) in KINDS.into_iter().enumerate() {
            let y = 84 + 60 * i as i32;
            canvas.rect(16, y, 216, 44, ACTIVE);
            text(
                canvas,
                kind.name(),
                30,
                y + 14,
                if self.placing == Some(kind) {
                    GOLD
                } else {
                    WHITE
                },
            );
        }
        text(canvas, "LAYOUT", 16, 318, MUTED);
        for (i, flow) in FLOWS.into_iter().enumerate() {
            let y = 344 + 56 * i as i32;
            canvas.rect(16, y, 216, 44, ACTIVE);
            text(
                canvas,
                ["FREE", "ROW", "COLUMN"][i],
                30,
                y + 14,
                if flow == layout.flow { GOLD } else { MINT },
            );
        }
        text(canvas, "TAB   CYCLE", 16, 536, MUTED);
        if let Some(i) = self.selected.filter(|&i| i < layout.items.len()) {
            let item = &layout.items[i];
            let [x, y, w, h] = layout.bounds(i);
            text(
                canvas,
                &format!("{}  {x},{y}", item.kind.name()),
                836,
                94,
                MINT,
            );
            text(canvas, "CAPTION", 836, 120, MUTED);
            canvas.rect(836, 144, 256, 44, ACTIVE);
            let skip = item.text.chars().count().saturating_sub(18);
            let caption = item
                .text
                .chars()
                .skip(skip)
                .collect::<String>()
                .to_ascii_uppercase();
            text(
                canvas,
                &caption,
                844,
                158,
                if self.caption.is_some() { GOLD } else { WHITE },
            );
            for (top, label, value, enabled) in [
                (224, "WIDTH", w, layout.flow != Flow::Row),
                (292, "HEIGHT", h, layout.flow != Flow::Column),
                (360, "VALUE", item.value, item.kind == Kind::Slider),
            ] {
                if enabled {
                    canvas.rect(836, top, 256, 44, ACTIVE);
                    text(
                        canvas,
                        &format!("-  {label:<6} {value:3}   +"),
                        848,
                        top + 14,
                        WHITE,
                    );
                }
            }
            canvas.rect(836, 440, 256, 44, ACTIVE);
            text(canvas, "DELETE", 850, 454, GOLD);
            if item.kind != Kind::Label {
                text(canvas, "ROOT EVENT", 836, 496, MUTED);
                canvas.rect(836, 520, 256, 44, ACTIVE);
                let name = item
                    .event
                    .as_deref()
                    .unwrap_or(if e.root_events().next().is_some() {
                        "OFF"
                    } else {
                        "NO ROOT SCRIPT"
                    });
                let color = if item.event.is_some() && !e.root_events().any(|s| s == name) {
                    GOLD
                } else {
                    MINT
                };
                text(
                    canvas,
                    &name
                        .chars()
                        .take(18)
                        .collect::<String>()
                        .to_ascii_uppercase(),
                    850,
                    534,
                    color,
                );
            }
        }
        let hint = if self.caption.is_some() {
            "TYPE   ENTER APPLY   ESC CANCEL"
        } else if self.placing.is_some() {
            "CLICK CANVAS TO PLACE"
        } else {
            "CHOOSE A WIDGET OR DRAG TO MOVE"
        };
        text(canvas, hint, 256, 74, GOLD);
        text(
            canvas,
            &status
                .chars()
                .take(80)
                .collect::<String>()
                .to_ascii_uppercase(),
            20,
            610,
            MINT,
        );
        Ok(())
    }
}
