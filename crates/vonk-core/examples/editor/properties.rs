use crate::state::{Editor, Result};
use vonk_core::{
    input::{Button, Key},
    render::{Canvas, Color},
    text::Font,
    ui::widgets::{Change, Input, Paint, Theme, Ui, Widget},
    window::{Event, UiEvent},
};

const X: i32 = 284;
const Y: i32 = 124;
const WIDTH: i32 = 536;
const HEIGHT: i32 = 440;
const APPLY: u32 = 10;
const CANCEL: u32 = 11;

pub(super) fn open(editor: &Editor) -> Result<Ui> {
    use Widget::{Footer, Label, Row, Scroll, Slider, Text};
    let name = editor.rows()[editor.selected].1.to_owned();
    let mut rows = vec![Row(vec![Label("ENTITY NAME".into()), Text(0, name, 128)])];
    for (i, value) in editor.fields()?.into_iter().enumerate() {
        let value = i32::try_from(value)?;
        let (label, min, max) = match i / 3 {
            0 => ("POSITION", -100, 100),
            1 => ("ROTATION DEG", -180, 180),
            _ => ("SCALE %", 1, 300),
        };
        let axis = ["X", "Y", "Z"][i % 3];
        rows.push(Slider(
            i as u32 + 1,
            format!("{label}  {axis}"),
            min.min(value),
            max.max(value),
            value,
        ));
    }
    let mut ui = Ui::new(Footer(
        44,
        vec![
            Scroll(44, rows),
            Row(vec![
                Widget::Button(CANCEL, "ESC   CANCEL".into()),
                Widget::Button(APPLY, "APPLY CHANGES".into()),
            ]),
        ],
    ))
    .ok_or("Name exceeds 128 characters or contains control codes")?;
    ui.layout(WIDTH, HEIGHT);
    ui.input(Input::Next);
    Ok(ui)
}

pub(super) fn event(
    ui: &mut Ui,
    e: &mut Editor,
    event: &UiEvent,
    pointer: (i32, i32),
) -> Result<bool> {
    let (x, y) = (pointer.0.saturating_sub(X), pointer.1.saturating_sub(Y));
    let input = match event {
        UiEvent::Text(s) => Input::Insert(s),
        UiEvent::Backspace => Input::Backspace,
        UiEvent::Tab(true) => Input::Previous,
        UiEvent::Tab(false) => Input::Next,
        UiEvent::Wheel(n) => Input::Wheel(x, y, n.saturating_mul(52)),
        UiEvent::Platform(event) => match event {
            Event::Pointer(..) => Input::Move(x, y),
            Event::Button(Button::Mouse(1), true) => Input::Down(x, y),
            Event::Button(Button::Mouse(1), false) => Input::Up(x, y),
            Event::Button(Button::Key(key), true) => match key {
                Key::Escape => return Ok(true),
                Key::Left => Input::Left,
                Key::Right => Input::Right,
                Key::Up => Input::Previous,
                Key::Down => Input::Next,
                Key::Enter => Input::Activate,
                _ => return Ok(false),
            },
            Event::Focus(false) => Input::Blur,
            _ => return Ok(false),
        },
    };
    match ui.input(input) {
        Some(Change::Click(CANCEL)) => Ok(true),
        Some(Change::Click(APPLY) | Change::Submit(0)) => {
            let Some(Widget::Text(_, name, _)) = ui.widget(0) else {
                return Err("Missing name".into());
            };
            let mut fields = e.fields()?;
            for (i, v) in fields.iter_mut().enumerate() {
                if let Some(Widget::Slider(.., value)) = ui.widget(i as u32 + 1) {
                    *v = i64::from(*value);
                }
            }
            e.properties(name, fields)?;
            Ok(true)
        }
        _ => Ok(false),
    }
}

pub(super) fn draw(ui: &Ui, canvas: &mut Canvas, font: &Font) {
    let theme = Theme::default();
    let rgb = |[r, g, b]: [u8; 3]| Color::rgb(r, g, b);
    canvas.rect(256, 64, 560, 528, Color::rgb(15, 20, 28));
    font.draw(canvas, "ENTITY PROPERTIES", X, 80, 2, rgb(theme.accent));
    font.draw(canvas, "TAB  /  SCROLL", X + 350, 80, 2, rgb(theme.ink));
    paint(ui, canvas, font, X, Y);
}

pub(super) fn paint(ui: &Ui, canvas: &mut Canvas, font: &Font, left: i32, top: i32) {
    let rgb = |[r, g, b]: [u8; 3]| Color::rgb(r, g, b);
    for p in ui.paint(&Theme::default()) {
        match p {
            Paint::Fill(r, c) => canvas.rect(
                left + r.x,
                top + r.y,
                r.w.unsigned_abs(),
                r.h.unsigned_abs(),
                rgb(c),
            ),
            Paint::Text(x, y, s, c) => font.draw(
                canvas,
                &s.to_ascii_uppercase(),
                left + x,
                top + y,
                2,
                rgb(c),
            ),
        }
    }
}
