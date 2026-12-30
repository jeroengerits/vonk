use std::process::Command;

use sdl2::event::{Event as Native, WindowEvent};
use sdl2::keyboard::{Keycode, Mod, Scancode};
use sdl2::mouse::MouseButton;
use vonk_input::{Button, Key};
use vonk_window::{Error, Event, Window};

#[path = "../tests/support/fixtures.rs"]
mod fixtures;

#[test]
fn dimensions_are_checked_before_video_startup() {
    assert!(matches!(Window::new("test", 0, 4), Err(Error::Dimensions)));
}

#[test]
fn dummy_desktop() -> Result<(), Box<dyn std::error::Error>> {
    // Each child gets its own SDL globals and drivers without mutating the test runner's environment.
    if std::env::var_os("VONK_WINDOW_SMOKE").is_none() {
        for driver in ["dummy", "unavailable"] {
            let status = Command::new(std::env::current_exe()?)
                .args(["--exact", "dummy_desktop", "--nocapture"])
                .env("VONK_WINDOW_SMOKE", "1")
                .env("SDL_VIDEODRIVER", "dummy")
                .env("SDL_AUDIODRIVER", driver)
                .status()?;
            assert!(status.success(), "audio driver: {driver}");
        }
        return Ok(());
    }

    assert_eq!(std::env::var("SDL_VIDEODRIVER")?, "dummy");
    assert!(matches!(
        Window::new("invalid\0title", 8, 6),
        Err(Error::Video(_))
    ));
    let mut window = Window::new("Frame", 8, 6)?;
    assert!(Window::new("second pump", 8, 6).is_err());
    let rgb = [127; 8 * 6 * 3];
    assert_eq!(
        window.present(&rgb[1..]),
        Err(Error::FrameLength {
            expected: 144,
            actual: 143
        })
    );
    assert_eq!(
        window.present(&[0; 145]),
        Err(Error::FrameLength {
            expected: 144,
            actual: 145
        })
    );
    window.present(&rgb)?;
    window.present(&rgb)?;
    #[cfg(feature = "gpu")]
    {
        use vonk_render::{Camera, Canvas, Color, Paint, Rect, Scene, Sprite, Texture};

        let background = Color::rgb(1, 2, 3);
        assert!(window.present_scene(&mut fixtures::layers(), background, None)?);
        let mut pixels = Vec::new();
        assert!(window.present_scene(&mut fixtures::layers(), background, Some(&mut pixels))?);
        let mut expected = [1, 2, 3].repeat(48);
        expected[..6].copy_from_slice(&[0, 255, 0, 255, 0, 0]);
        assert_eq!(pixels, expected);
        let texture = Texture::new(2, 1, vec![255, 0, 0, 255, 255, 255, 255, 128]).unwrap();
        let mut scene = Scene::default();
        let clear = Color::rgb(0, 0, 0);
        let bounds = Rect::new(0, 0, 2, 1);
        scene.push(
            2,
            bounds,
            Paint::Image(Sprite::new(&texture, bounds).unwrap()),
        );
        scene.push(
            1,
            Rect::new(-1, 0, 2, 2),
            Paint::Solid(Color::rgb(0, 255, 0)),
        );
        let mut bytes = vec![];
        assert!(window.present_scene(&mut scene, clear, Some(&mut bytes))?);
        let mut expected = Canvas::new(8, 6)?;
        scene.draw(
            &mut expected,
            Camera::new(Rect::new(0, 0, 8, 6), [4., 3.], 1., 0.).unwrap(),
        );
        assert_eq!(bytes.len(), expected.pixels().len());
        assert!(
            bytes
                .iter()
                .zip(expected.pixels())
                .all(|(a, b)| a.abs_diff(*b) <= 1)
        );
        scene.push(
            3,
            Rect::new(0, 0, 3, 1),
            Paint::Image(Sprite::new(&texture, bounds).unwrap()),
        );
        assert!(!window.present_scene(&mut scene, clear, None)?);
    }
    #[cfg(feature = "audio")]
    {
        let audio = window.audio();
        assert!(std::ptr::eq(audio, window.audio()));
        audio.clear_audio();
        assert_eq!(audio.queued_samples(), 0);
        audio.queue_audio(&[0.0; 48_000]);
        let queued = window.audio().queued_samples();
        assert!(queued <= 4_800);
        if std::env::var("SDL_AUDIODRIVER")? == "dummy" {
            assert!(queued > 0);
        } else {
            assert_eq!(queued, 0);
        }
        window.audio().clear_audio();
        assert_eq!(window.audio().queued_samples(), 0);
    }

    let _ = window.poll();
    let sdl = sdl2::init()?;
    let events = sdl.event()?;
    for event in fixtures::focus_events() {
        events.push_event(event)?;
    }
    assert_eq!(
        window.poll(),
        [
            Event::Focus(false),
            Event::Focus(true),
            Event::Button(Button::Key(Key::W), true),
        ]
    );
    assert!(window.poll().is_empty());
    #[cfg(feature = "gpu")]
    {
        assert!(window.present_scene(
            &mut vonk_render::Scene::default(),
            vonk_render::Color::rgb(0, 0, 0),
            None
        )?);
        window.present(&rgb)?;
    }
    let win = |win_event| Native::Window {
        timestamp: 0,
        window_id: 1,
        win_event,
    };
    let key = |code, repeat| Native::KeyDown {
        timestamp: 0,
        window_id: 1,
        scancode: Some(code),
        keycode: Keycode::from_scancode(code),
        keymod: Mod::NOMOD,
        repeat,
    };
    use vonk_window::UiEvent;
    let _ = window.poll_ui();
    for event in fixtures::focus_events() {
        events.push_event(event)?;
    }
    assert_eq!(
        window.poll_ui(),
        [
            UiEvent::Platform(Event::Focus(false)),
            UiEvent::Platform(Event::Focus(true)),
            UiEvent::Backspace,
            UiEvent::Platform(Event::Button(Button::Key(Key::W), true)),
        ]
    );
    assert!(window.poll_ui().is_empty());
    for event in [
        key(Scancode::Tab, false),
        key(Scancode::Backspace, true),
        Native::MouseWheel {
            timestamp: 0,
            window_id: 1,
            which: 0,
            x: 0,
            y: -2,
            direction: sdl2::mouse::MouseWheelDirection::Normal,
            precise_x: 0.,
            precise_y: -2.,
            mouse_x: 1,
            mouse_y: 1,
        },
        win(WindowEvent::FocusLost),
        key(Scancode::Tab, false),
        win(WindowEvent::FocusGained),
    ] {
        events.push_event(event)?;
    }
    assert_eq!(
        window.poll_ui(),
        [
            UiEvent::Tab(false),
            UiEvent::Backspace,
            UiEvent::Wheel(2),
            UiEvent::Platform(Event::Focus(false)),
            UiEvent::Platform(Event::Focus(true))
        ]
    );
    for event in [
        key(Scancode::W, false),
        key(Scancode::Left, false),
        key(Scancode::Left, true),
        win(WindowEvent::FocusLost),
        key(Scancode::Left, false),
        win(WindowEvent::FocusGained),
        Native::KeyUp {
            timestamp: 0,
            window_id: 1,
            scancode: Some(Scancode::Left),
            keycode: Some(Keycode::LEFT),
            keymod: Mod::NOMOD,
            repeat: false,
        },
        Native::MouseButtonDown {
            timestamp: 0,
            window_id: 1,
            which: 0,
            mouse_btn: MouseButton::Left,
            clicks: 1,
            x: 2,
            y: 3,
        },
        Native::MouseButtonUp {
            timestamp: 0,
            window_id: 1,
            which: 0,
            mouse_btn: MouseButton::Left,
            clicks: 1,
            x: -1,
            y: 3,
        },
        Native::ControllerButtonDown {
            timestamp: 0,
            which: 7,
            button: sdl2::controller::Button::A,
        },
        Native::ControllerButtonUp {
            timestamp: 0,
            which: 7,
            button: sdl2::controller::Button::A,
        },
        win(WindowEvent::SizeChanged(8, 6)),
        win(WindowEvent::Minimized),
    ] {
        events.push_event(event)?;
    }
    let queued: Vec<Native> = events.peek_events(64);
    let controller = queued
        .iter()
        .find_map(|event| match event {
            Native::ControllerButtonDown { which, .. } => Some(*which),
            _ => None,
        })
        .expect("SDL queued a controller press");
    assert_eq!(
        window.poll(),
        [
            Event::Button(Button::Key(Key::W), true),
            Event::Button(Button::Key(Key::Left), true),
            Event::Focus(false),
            Event::Focus(true),
            Event::Button(Button::Key(Key::Left), false),
            Event::Pointer(2, 3),
            Event::Button(Button::Mouse(1), true),
            Event::Pointer(-1, -1),
            Event::Button(Button::Mouse(1), false),
            Event::Button(Button::Controller(controller, 0), true),
            Event::Button(Button::Controller(controller, 0), false),
            Event::Resized(8, 6),
            Event::Resized(0, 0),
        ]
    );
    let axis = |value| Native::ControllerAxisMotion {
        timestamp: 0,
        which: 7,
        axis: sdl2::controller::Axis::LeftX,
        value,
    };
    for event in [
        axis(8191),
        axis(16384),
        axis(14000),
        axis(8192),
        axis(i16::MIN),
        axis(i16::MAX),
        Native::ControllerDeviceRemoved {
            timestamp: 0,
            which: 7,
        },
    ] {
        events.push_event(event)?;
    }
    let positive = Button::Axis(controller, 0, true);
    let negative = Button::Axis(controller, 0, false);
    assert_eq!(
        window.poll(),
        [
            Event::Button(positive, true),
            Event::Button(positive, false),
            Event::Button(negative, true),
            Event::Button(negative, false),
            Event::Button(positive, true),
            Event::Button(positive, false),
        ]
    );
    window.present(&rgb)?;
    #[cfg(feature = "gpu")]
    assert!(!window.present_scene(
        &mut vonk_render::Scene::default(),
        vonk_render::Color::rgb(0, 0, 0),
        None
    )?);
    events.push_event(win(WindowEvent::Restored))?;
    assert_eq!(window.poll(), [Event::Resized(8, 6)]);
    #[cfg(feature = "gpu")]
    {
        assert!(window.present_scene(
            &mut vonk_render::Scene::default(),
            vonk_render::Color::rgb(0, 0, 0),
            None
        )?);
        window.invalidate_renderer();
        window.present(&rgb)?;
        assert!(!window.present_scene(
            &mut fixtures::layers(),
            vonk_render::Color::rgb(1, 2, 3),
            None
        )?);
        assert!(!window.present_scene(
            &mut vonk_render::Scene::default(),
            vonk_render::Color::rgb(0, 0, 0),
            None
        )?);
    }
    window.present(&rgb)?;
    events.push_event(key(Scancode::F11, false))?;
    events.push_event(key(Scancode::F11, true))?;
    assert!(!window.poll().iter().any(|e| matches!(e, Event::Button(..))));
    events.push_event(win(WindowEvent::Close))?;
    assert!(window.poll().contains(&Event::Quit));
    drop(window);
    Window::new("reopened", 8, 6)?.present(&rgb)?;
    Ok(())
}
