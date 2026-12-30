use sdl2::event::{Event, WindowEvent};
use sdl2::keyboard::{Keycode, Mod, Scancode};

pub fn focus_events() -> [Event; 5] {
    let focus = |win_event| Event::Window {
        timestamp: 0,
        window_id: 1,
        win_event,
    };
    let press = |code| Event::KeyDown {
        timestamp: 0,
        window_id: 1,
        scancode: Some(code),
        keycode: Keycode::from_scancode(code),
        keymod: Mod::NOMOD,
        repeat: false,
    };
    [
        focus(WindowEvent::FocusLost),
        press(Scancode::W),
        focus(WindowEvent::FocusGained),
        press(Scancode::Backspace),
        press(Scancode::W),
    ]
}

#[cfg(feature = "gpu")]
pub fn layers() -> vonk_render::Scene<'static> {
    use vonk_render::{Color, Paint, Rect, Scene};

    let mut scene = Scene::default();
    scene.push(
        2,
        Rect::new(1, 0, 1, 1),
        Paint::Solid(Color::rgb(255, 0, 0)),
    );
    scene.push(
        1,
        Rect::new(-1, 0, 3, 1),
        Paint::Solid(Color::rgb(0, 255, 0)),
    );
    scene
}
