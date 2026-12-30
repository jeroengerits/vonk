#[path = "../examples/editor/state.rs"]
mod state;
#[path = "../examples/editor/view.rs"]
mod view;

use state::{Action, Editor};
use vonk_core::{
    input::{Button, Key},
    window::Event,
};

fn file() -> std::path::PathBuf {
    std::env::temp_dir().join(format!(
        "vonk-editor-{}-{}.json",
        std::process::id(),
        std::thread::current().name().unwrap()
    ))
}

#[test]
#[ignore = "requires a graphics adapter"]
fn graph_panel_authors_payload_nodes_and_edits_text_as_one_change() {
    use vonk_core::{script::Op, window::UiEvent};
    let mut e = Editor::open(&file()).unwrap();
    let mut p = view::Preview::new().unwrap();
    p.graph = Some(Default::default());
    for (x, y) in [(650, 575), (762, 575), (260, 140)] {
        for event in [
            Event::Pointer(x, y),
            Event::Button(Button::Mouse(1), true),
            Event::Button(Button::Mouse(1), false),
        ] {
            p.event(&mut e, event).unwrap();
        }
    }
    let blank = p.frame(&e, "READY").unwrap();
    p.ui_event(&mut e, &UiEvent::Text("YES!".into())).unwrap();
    p.ui_event(&mut e, &UiEvent::Backspace).unwrap();
    assert_ne!(p.frame(&e, "READY").unwrap(), blank);
    p.event(&mut e, Event::Button(Button::Key(Key::Enter), true))
        .unwrap();
    assert_eq!(e.graph().unwrap().nodes[0].op, Op::Slider(0));
    assert_eq!(
        e.graph().unwrap().nodes[1].op,
        Op::TextEquals("YES".into(), 2)
    );
    e.apply(Action::Undo).unwrap();
    assert_eq!(
        e.graph().unwrap().nodes[1].op,
        Op::TextEquals(String::new(), 2)
    );
}

#[test]
fn widget_payloads_snapshot_each_change_and_roll_back_the_tick() {
    use state::layout::{Item, Kind, Layout};
    use vonk_core::{script::Op, window::UiEvent};
    let path = file();
    std::fs::write(&path, include_bytes!("../examples/editor/scripted.json")).unwrap();
    let mut e = Editor::open(&path).unwrap();
    let mut graph = e.graph().unwrap().clone();
    graph.nodes[1].op = Op::Slider(0);
    graph.nodes[1].next = Some(5);
    graph.nodes[7].next = Some(2);
    graph.nodes[2].op = Op::TextEquals("é猫".into(), 2);
    e.set_graph(&graph).unwrap();
    let mut layout = Layout::default();
    for (kind, y, name) in [(Kind::Slider, 0, "Run"), (Kind::Text, 60, "Reset")] {
        let mut item = Item::new(kind, 0, y);
        item.event = Some(name.into());
        item.text.clear();
        layout.items.push(item);
    }
    e.set_layout(&layout).unwrap();
    e.apply(Action::Save).unwrap();
    let e = Editor::open(&path).unwrap();
    assert_eq!(e.layout(), layout);
    assert_eq!(e.graph(), Some(&graph));
    let mut g = state::Play::start(&e).unwrap();
    let click = |g: &mut state::Play, x, y| {
        g.input(Event::Pointer(x, y));
        for down in [true, false] {
            g.input(Event::Button(Button::Mouse(1), down));
        }
    };
    click(&mut g, 407, 112);
    click(&mut g, 266, 170);
    g.ui_input(&UiEvent::Text("é猫".into()));
    g.input(Event::Button(Button::Key(Key::Enter), true));
    click(&mut g, 330, 170);
    g.ui_input(&UiEvent::Text("!".into()));
    g.advance(&e, 99).unwrap();
    assert_eq!(g.position()[1], 0);
    g.advance(&e, 1).unwrap();
    assert_eq!(g.position()[1], 101);
    g.input(Event::Button(Button::Key(Key::Enter), true));
    g.advance(&e, 100).unwrap();
    assert_eq!(g.position()[1], 0);
    let mut e = e;
    graph.nodes[1].next = Some(4);
    graph.nodes[4].op = Op::Add(0, i32::MAX);
    e.set_graph(&graph).unwrap();
    let mut g = state::Play::start(&e).unwrap();
    click(&mut g, 264, 112);
    click(&mut g, 407, 112);
    click(&mut g, 264, 112);
    assert!(g.advance(&e, 100).is_err());
    assert_eq!((g.position(), g.ticks, g.paused), ([0; 3], 0, true));
    g.pause(false);
    g.advance(&e, 100).unwrap();
    assert_eq!(g.position(), [0; 3]);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn widget_callbacks_follow_tick_order_and_cancel_on_blur() {
    use state::layout::{Item, Kind, Layout};
    use vonk_core::window::UiEvent;
    let path = file();
    std::fs::write(&path, include_bytes!("../examples/editor/scripted.json")).unwrap();
    let mut e = Editor::open(&path).unwrap();
    let mut layout = Layout::default();
    for (i, kind) in [Kind::Button, Kind::Slider, Kind::Text]
        .into_iter()
        .enumerate()
    {
        let mut item = Item::new(kind, 0, i as i32 * 60);
        item.event = Some("Run".into());
        layout.items.push(item);
    }
    e.set_layout(&layout).unwrap();
    e.apply(Action::Save).unwrap();
    let mut g = state::Play::start(&e).unwrap();
    let mouse = |down| Event::Button(Button::Mouse(1), down);
    let click = |g: &mut state::Play, y| {
        g.input(Event::Pointer(270, y));
        g.input(mouse(true));
        g.input(mouse(false));
    };
    click(&mut g, 110);
    assert!(!g.advance(&e, 99).unwrap());
    assert_eq!(g.position()[1], 0);
    g.advance(&e, 101).unwrap();
    assert_eq!(g.position()[1], 1);
    click(&mut g, 170);
    g.advance(&e, 100).unwrap();
    assert_eq!(g.position()[1], 2);
    click(&mut g, 230);
    g.ui_input(&UiEvent::Text("hi".into()));
    g.input(Event::Button(Button::Key(Key::Enter), true));
    g.advance(&e, 100).unwrap();
    assert_eq!(g.position()[1], 3);
    click(&mut g, 110);
    g.input(Event::Focus(false));
    g.pause(false);
    g.advance(&e, 100).unwrap();
    assert_eq!(g.position()[1], 3);
    assert_eq!(e.layout(), layout);
    assert!(!e.dirty());
    let reset = |down| Event::Button(Button::Key(Key::R), down);
    g.input(reset(true));
    g.input(reset(false));
    click(&mut g, 110);
    g.advance(&e, 100).unwrap();
    assert_eq!(g.position()[1], 1);
    click(&mut g, 110);
    g.input(reset(true));
    g.input(reset(false));
    g.advance(&e, 100).unwrap();
    assert_eq!(g.position()[1], 0);
    let mut graph = e.graph().unwrap().clone();
    graph.nodes[4].op = vonk_core::script::Op::Add(0, i32::MAX);
    e.set_graph(&graph).unwrap();
    e.apply(Action::Field(1)).unwrap();
    e.apply(Action::Adjust(1)).unwrap();
    let mut failing = state::Play::start(&e).unwrap();
    failing.input(Event::Button(Button::Key(Key::Right), true));
    click(&mut failing, 110);
    assert!(failing.advance(&e, 100).is_err());
    assert_eq!(failing.position(), [0, 1, 0]);
    assert!(failing.paused);
    assert_eq!(failing.ticks, 0);
    std::fs::remove_file(path).unwrap();
}

#[test]
#[ignore = "requires a graphics adapter"]
fn designer_binds_root_event_and_play_dispatches_only_on_release_inside() {
    use state::layout::{Item, Kind, Layout};
    let path = file();
    std::fs::write(&path, include_bytes!("../examples/editor/scripted.json")).unwrap();
    let mut e = Editor::open(&path).unwrap();
    let mut layout = Layout::default();
    layout.items.push(Item::new(Kind::Button, 0, 0));
    e.set_layout(&layout).unwrap();
    let mut p = view::Preview::new().unwrap();
    p.open_designer();
    let mouse = |down| Event::Button(Button::Mouse(1), down);
    let key = |k| Event::Button(Button::Key(k), true);
    for (x, y) in [(270, 110), (920, 540)] {
        for event in [Event::Pointer(x, y), mouse(true), mouse(false)] {
            p.event(&mut e, event).unwrap();
        }
    }
    assert_eq!(e.layout().items[0].event.as_deref(), Some("Run"));
    e.apply(Action::Undo).unwrap();
    assert_eq!(e.layout(), layout);
    e.apply(Action::Redo).unwrap();
    e.apply(Action::Save).unwrap();
    e = Editor::open(&path).unwrap();
    for event in [
        key(Key::Escape),
        Event::Pointer(190, 615),
        mouse(true),
        mouse(false),
        Event::Pointer(270, 110),
        mouse(true),
        Event::Pointer(800, 510),
        mouse(false),
    ] {
        p.event(&mut e, event).unwrap();
    }
    p.advance_play(&e, 100).unwrap();
    assert_eq!(p.play.as_ref().unwrap().position()[1], 0);
    p.event(&mut e, Event::Pointer(270, 110)).unwrap();
    let before = p.frame(&e, "READY").unwrap();
    p.event(&mut e, mouse(true)).unwrap();
    assert_ne!(before, p.frame(&e, "READY").unwrap());
    p.event(&mut e, mouse(false)).unwrap();
    p.advance_play(&e, 100).unwrap();
    assert_eq!(p.play.as_ref().unwrap().position()[1], 1);
    p.event(&mut e, key(Key::Escape)).unwrap();
    assert_eq!(e.fields().unwrap()[1], 0);
    assert!(!e.dirty());
    std::fs::remove_file(path).unwrap();
}

#[test]
fn ui_layout_rejects_bad_geometry_and_round_trips_history() {
    use state::layout::{Flow, Item, Kind, Layout};
    let path = file();
    let mut editor = Editor::open(&path).unwrap();
    let mut layout = Layout::default();
    layout.items.push(Item::new(Kind::Button, 20, 30));
    editor.set_layout(&layout).unwrap();
    editor.apply(Action::Save).unwrap();
    assert_eq!(Editor::open(&path).unwrap().layout(), layout);
    let mut bad = layout.clone();
    bad.items[0].x = i32::MAX;
    assert!(editor.set_layout(&bad).is_err());
    assert!(!editor.dirty());
    layout.items.push(Item::new(Kind::Slider, 10, 120));
    layout.flow = Flow::Row;
    editor.set_layout(&layout).unwrap();
    assert_eq!(layout.bounds(1), [284, 0, 276, 40]);
    editor.apply(Action::Undo).unwrap();
    assert!(!editor.dirty());
    editor.apply(Action::Redo).unwrap();
    assert_eq!(editor.layout(), layout);
    std::fs::remove_file(path).unwrap();
}

#[test]
#[ignore = "requires a graphics adapter"]
fn visual_ui_placement_edit_drag_preview_and_reopen() {
    use vonk_core::window::UiEvent;
    let path = file();
    let mut e = Editor::open(&path).unwrap();
    let mut p = view::Preview::new().unwrap();
    let mouse = |down| Event::Button(Button::Mouse(1), down);
    let key = |key| Event::Button(Button::Key(key), true);
    let click = |p: &mut view::Preview, e: &mut Editor, x, y| {
        for event in [Event::Pointer(x, y), mouse(true), mouse(false)] {
            p.event(e, event).unwrap();
        }
    };
    click(&mut p, &mut e, 600, 616);
    let empty = p.frame(&e, "READY").unwrap();
    click(&mut p, &mut e, 60, 172);
    click(&mut p, &mut e, 300, 150);
    assert_eq!(e.layout().bounds(0), [44, 50, 160, 40]);
    let button = p.frame(&e, "READY").unwrap();
    assert_ne!(button, empty);
    let pixel = |x: usize, y: usize| 3 * (1104 * y + x);
    let at = pixel(302, 152);
    assert_eq!(&button[at..at + 3], &[32, 44, 61]);
    click(&mut p, &mut e, 900, 164);
    p.ui_event(&mut e, &UiEvent::Text(" GO".into())).unwrap();
    p.event(&mut e, key(Key::Enter)).unwrap();
    assert_eq!(e.layout().items[0].text, "BUTTON GO");
    let edited = p.frame(&e, "READY").unwrap();
    assert_ne!(edited, button);
    click(&mut p, &mut e, 1020, 240);
    assert_eq!(e.layout().bounds(0), [44, 50, 168, 40]);
    p.event(&mut e, key(Key::Q)).unwrap();
    click(&mut p, &mut e, 900, 164);
    p.ui_event(&mut e, &UiEvent::Backspace).unwrap();
    p.event(&mut e, key(Key::Escape)).unwrap();
    for event in [
        Event::Pointer(310, 160),
        mouse(true),
        Event::Pointer(650, 300),
        Event::Focus(false),
        mouse(false),
    ] {
        p.event(&mut e, event).unwrap();
    }
    assert_eq!(p.frame(&e, "READY").unwrap(), edited);
    for event in [
        Event::Pointer(310, 160),
        mouse(true),
        Event::Pointer(330, 170),
        Event::Pointer(410, 240),
        mouse(false),
    ] {
        p.event(&mut e, event).unwrap();
    }
    let moved = p.frame(&e, "READY").unwrap();
    assert_eq!(e.layout().bounds(0), [144, 130, 160, 40]);
    p.event(&mut e, key(Key::Q)).unwrap();
    assert_eq!(p.frame(&e, "READY").unwrap(), edited);
    p.event(&mut e, key(Key::W)).unwrap();
    assert_eq!(p.frame(&e, "READY").unwrap(), moved);
    click(&mut p, &mut e, 60, 232);
    click(&mut p, &mut e, 400, 230);
    click(&mut p, &mut e, 1040, 380);
    assert_eq!(e.layout().items[1].value, 55);
    p.ui_event(&mut e, &UiEvent::Tab(false)).unwrap();
    click(&mut p, &mut e, 1040, 300);
    assert_eq!(e.layout().items[0].height, 48);
    click(&mut p, &mut e, 60, 412);
    assert_eq!(e.layout().bounds(1), [284, 0, 276, 40]);
    p.event(&mut e, key(Key::S)).unwrap();
    p.event(&mut e, key(Key::Escape)).unwrap();
    click(&mut p, &mut e, 190, 615);
    let play = p.frame(&e, "READY").unwrap();
    let at = pixel(258, 102);
    assert_eq!(&play[at..at + 3], &[32, 44, 61]);
    let mut reopened = Editor::open(&path).unwrap();
    assert_eq!(reopened.layout(), e.layout());
    let mut other = view::Preview::new().unwrap();
    click(&mut other, &mut reopened, 190, 615);
    assert_eq!(other.frame(&reopened, "READY").unwrap(), play);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn world_recipe_edits_are_validated_and_saved_with_the_scene() {
    use vonk_core::procedural::{Graph, Node};
    let path = file();
    let mut e = Editor::open(&path).unwrap();
    let mut recipe = Graph::default();
    e.set_world(Some(&recipe)).unwrap();
    e.apply(Action::Save).unwrap();
    recipe.nodes[0] = Node::Terrace { input: 2, steps: 5 };
    assert!(e.set_world(Some(&recipe)).is_err());
    assert!(!e.dirty());
    assert_eq!(e.world_recipe(), Some(&Graph::default()));
    e.set_world(None).unwrap();
    assert!(e.world_recipe().is_none());
    e.apply(Action::Undo).unwrap();
    assert_eq!(
        Editor::open(&path).unwrap().world_recipe(),
        e.world_recipe()
    );
    std::fs::remove_file(path).unwrap();
}

#[test]
#[ignore = "requires a graphics adapter"]
fn world_panel_pages_and_joins_fields_across_save_undo_and_replay() {
    let path = file();
    std::fs::write(&path, include_bytes!("../examples/editor/world.json")).unwrap();
    let mut e = Editor::open(&path).unwrap();
    let mut p = view::Preview::new().unwrap();
    let click = |p: &mut view::Preview, e: &mut Editor, x, y| {
        p.event(e, Event::Pointer(x, y)).unwrap();
        p.event(e, Event::Button(Button::Mouse(1), true)).unwrap();
    };
    click(&mut p, &mut e, 300, 615);
    let legacy = p.viewport_pixels(&e).unwrap();
    click(&mut p, &mut e, 880, 592);
    let joined = p.viewport_pixels(&e).unwrap();
    assert_ne!(joined, legacy);
    assert_eq!(
        e.world_recipe().unwrap().generate().unwrap().dimensions(),
        (129, 65)
    );
    e.apply(Action::Undo).unwrap();
    assert_eq!(p.viewport_pixels(&e).unwrap(), legacy);
    e.apply(Action::Redo).unwrap();
    click(&mut p, &mut e, 1010, 592);
    for _ in 0..5 {
        click(&mut p, &mut e, 940, 498);
    }
    let g = e.world_recipe().unwrap();
    assert_eq!((g.version, g.nodes.len(), g.output), (2, 11, 10));
    assert_eq!(g.generate().unwrap().dimensions(), (129, 129));
    p.frame(&e, "READY").unwrap();
    click(&mut p, &mut e, 80, 120);
    click(&mut p, &mut e, 900, 210);
    assert_eq!(e.world_recipe().unwrap().output, 8);
    click(&mut p, &mut e, 500, 74);
    click(&mut p, &mut e, 80, 120);
    click(&mut p, &mut e, 900, 210);
    assert_eq!(e.world_recipe().unwrap().output, 0);
    e.apply(Action::Undo).unwrap();
    let pixels = p.viewport_pixels(&e).unwrap();
    e.apply(Action::Save).unwrap();
    let reopened = Editor::open(&path).unwrap();
    assert_eq!(reopened.world_recipe(), e.world_recipe());
    assert_eq!(
        view::Preview::new()
            .unwrap()
            .viewport_pixels(&reopened)
            .unwrap(),
        pixels
    );
    std::fs::remove_file(path).unwrap();
}

#[test]
#[ignore = "requires a graphics adapter"]
fn world_panel_rewires_regenerates_and_reloads_identical_gpu_pixels() {
    let path = file();
    std::fs::write(&path, include_bytes!("../examples/editor/world.json")).unwrap();
    let mut e = Editor::open(&path).unwrap();
    let mut p = view::Preview::new().unwrap();
    let click = |p: &mut view::Preview, e: &mut Editor, x, y| {
        p.event(e, Event::Pointer(x, y)).unwrap();
        p.event(e, Event::Button(Button::Mouse(1), true)).unwrap();
    };
    click(&mut p, &mut e, 300, 615);
    let initial = p.viewport_pixels(&e).unwrap();
    click(&mut p, &mut e, 1010, 118);
    assert_eq!(e.world_recipe().unwrap().seed, 43);
    let changed = p.viewport_pixels(&e).unwrap();
    assert_ne!(initial, changed);
    e.apply(Action::Undo).unwrap();
    assert_eq!(initial, p.viewport_pixels(&e).unwrap());
    e.apply(Action::Redo).unwrap();
    click(&mut p, &mut e, 90, 248);
    click(&mut p, &mut e, 920, 276);
    assert_ne!(changed, p.viewport_pixels(&e).unwrap());
    click(&mut p, &mut e, 90, 183);
    click(&mut p, &mut e, 930, 450);
    assert_eq!(e.world_recipe().unwrap().nodes.len(), 5);
    let before_weight = p.viewport_pixels(&e).unwrap();
    p.event(&mut e, Event::Button(Button::Key(Key::Right), true))
        .unwrap();
    assert_ne!(before_weight, p.viewport_pixels(&e).unwrap());
    e.apply(Action::Save).unwrap();
    let reloaded = Editor::open(&path).unwrap();
    assert_eq!(reloaded.world_recipe(), e.world_recipe());
    assert_eq!(
        view::Preview::new()
            .unwrap()
            .viewport_pixels(&reloaded)
            .unwrap(),
        p.viewport_pixels(&e).unwrap()
    );
    std::fs::remove_file(path).unwrap();
}

#[test]
fn tick_dispatches_across_the_hierarchy_and_failure_discards_the_whole_tick() {
    use vonk_core::script::Op;
    let path = file();
    std::fs::write(&path, include_bytes!("../examples/editor/scripted.json")).unwrap();
    let mut e = Editor::open(&path).unwrap();
    let mut graph = e.graph().unwrap().clone();
    graph.nodes[0].op = Op::Event("Tick".into());
    e.set_graph(&graph).unwrap();
    e.apply(Action::Select(1)).unwrap();
    e.set_graph(&graph).unwrap();
    let mut game = state::Play::start(&e).unwrap();
    game.advance(&e, 200).unwrap();
    assert_eq!(game.position(), [0, 3, 0]);
    assert_eq!(game.models()[1].rows[1].w, 5.);
    graph.nodes[4].op = Op::Add(0, i32::MAX);
    e.set_graph(&graph).unwrap();
    let mut game = state::Play::start(&e).unwrap();
    game.input(Event::Button(Button::Key(Key::Right), true));
    assert!(game.advance(&e, 100).is_err());
    assert!(game.paused);
    assert_eq!(game.ticks, 0);
    assert_eq!(game.position(), [0, 1, 0]);
    assert_eq!(game.models(), e.transforms());
    std::fs::remove_file(path).unwrap();
}

#[test]
fn axis_aliases_migrate_swap_persist_and_release_independently() {
    use state::controls::{Panel, Profile};
    let path = file();
    let config = path.with_extension("controls.json");
    let e = Editor::open(&path).unwrap();
    let mut legacy = Profile::default().buttons;
    legacy[0] = Button::Key(Key::W);
    std::fs::write(
        &config,
        serde_json::to_vec(&serde_json::json!({"version":1,"buttons":legacy})).unwrap(),
    )
    .unwrap();
    let mut panel = Panel::open(&e).unwrap();
    assert_eq!(panel.profile.buttons, legacy);
    let click = |p: &mut Panel, x, y| {
        p.event(&e, Event::Button(Button::Mouse(1), true), (x, y))
            .unwrap()
    };
    let axis = |positive| Button::Axis(23, 0, positive);
    let send = |p: &mut Panel, b, down| p.event(&e, Event::Button(b, down), (0, 0)).unwrap();
    for (positive, y) in [(false, 110), (true, 170)] {
        click(&mut panel, 670, y);
        send(&mut panel, axis(positive), true);
    }
    let original = panel.profile.clone();
    click(&mut panel, 670, 110);
    send(&mut panel, axis(true), true);
    send(&mut panel, axis(true), true);
    assert_eq!(panel.profile, original);
    send(&mut panel, axis(true), false);
    send(&mut panel, axis(true), true);
    assert_eq!(
        panel.profile.alternate[..2],
        [Some(axis(true)), Some(axis(false))]
    );
    click(&mut panel, 670, 110);
    send(&mut panel, legacy[0], true);
    assert_eq!(panel.profile.alternate[0], Some(axis(true)));
    send(&mut panel, Button::Key(Key::Escape), true);
    assert!(click(&mut panel, 400, 540));
    let json: serde_json::Value = serde_json::from_slice(&std::fs::read(&config).unwrap()).unwrap();
    assert_eq!(json["version"], 2);
    let mut panel = Panel::open(&e).unwrap();
    assert_eq!(panel.profile.alternate[0], Some(axis(true)));
    let mut g = state::Play::start(&e).unwrap();
    let x = g.position()[0];
    g.input(Event::Button(legacy[0], true));
    g.input(Event::Button(axis(true), true));
    g.advance(&e, 100).unwrap();
    assert_eq!(g.position()[0], x - 1);
    g.input(Event::Button(legacy[0], false));
    g.advance(&e, 100).unwrap();
    assert_eq!(g.position()[0], x - 2);
    g.input(Event::Button(axis(true), false));
    g.advance(&e, 100).unwrap();
    assert_eq!(g.position()[0], x - 2);
    click(&mut panel, 670, 230);
    for down in [true, false, true] {
        send(&mut panel, legacy[3], down);
    }
    assert_eq!(panel.profile.buttons[3], legacy[3]);
    assert_eq!(panel.profile.alternate[2], None);
    for down in [true, false, true] {
        send(&mut panel, legacy[1], down);
    }
    assert_eq!(panel.profile.buttons[1], axis(false));
    assert_eq!(panel.profile.alternate[1], None);
    assert_eq!(panel.profile.alternate[2], Some(legacy[1]));
    click(&mut panel, 910, 110);
    assert_eq!(panel.profile.alternate[0], None);
    click(&mut panel, 700, 540);
    assert_eq!(panel.profile, Profile::default());
    let mut bad = json;
    bad["alternate"][0] = bad["buttons"][0].clone();
    std::fs::write(&config, serde_json::to_vec(&bad).unwrap()).unwrap();
    assert_eq!(Panel::open(&e).unwrap().profile, Profile::default());
    std::fs::remove_file(config).unwrap();
}

#[test]
fn bindings_capture_conflicts_persist_and_restore_defaults() {
    use state::controls::{Panel, Profile};
    let path = file();
    let editor = Editor::open(&path).unwrap();
    let mut panel = Panel::open(&editor).unwrap();
    let key = |k| Event::Button(Button::Key(k), true);
    let click = |panel: &mut Panel, y| {
        panel
            .event(&editor, Event::Button(Button::Mouse(1), true), (400, y))
            .unwrap()
    };
    click(&mut panel, 170);
    panel.event(&editor, key(Key::Left), (0, 0)).unwrap();
    assert_eq!(panel.profile, Profile::default());
    panel
        .event(
            &editor,
            Event::Button(Button::Key(Key::Left), false),
            (0, 0),
        )
        .unwrap();
    panel.event(&editor, key(Key::Left), (0, 0)).unwrap();
    assert_eq!(panel.profile.buttons[0], Button::Key(Key::Right));
    click(&mut panel, 110);
    panel.event(&editor, Event::Focus(false), (0, 0)).unwrap();
    panel.event(&editor, key(Key::W), (0, 0)).unwrap();
    assert_eq!(panel.profile.buttons[0], Button::Key(Key::Right));
    click(&mut panel, 110);
    assert!(panel.event(&editor, key(Key::P), (0, 0)).is_err());
    panel.event(&editor, key(Key::W), (0, 0)).unwrap();
    assert_eq!(panel.profile.buttons[0], Button::Key(Key::W));
    assert!(click(&mut panel, 540));
    let reopened = Editor::open(&path).unwrap();
    let mut game = state::Play::start(&reopened).unwrap();
    let start = game.position();
    game.input(key(Key::Right));
    game.advance(&reopened, 100).unwrap();
    assert_eq!(game.position(), start);
    game.input(key(Key::W));
    game.advance(&reopened, 100).unwrap();
    assert_eq!(game.position()[0], start[0] - 1);
    let mut panel = Panel::open(&reopened).unwrap();
    assert!(
        !panel
            .event(&reopened, Event::Button(Button::Mouse(1), true), (700, 540))
            .unwrap()
    );
    assert!(click(&mut panel, 540));
    assert_eq!(Panel::open(&editor).unwrap().profile, Profile::default());
    std::fs::remove_file(path.with_extension("controls.json")).unwrap();
}

#[test]
fn runtime_consumes_taps_once_and_freezes_without_catch_up() {
    let path = file();
    let original = include_bytes!("../examples/editor/scripted.json");
    std::fs::write(&path, original).unwrap();
    let mut e = Editor::open(&path).unwrap();
    e.apply(Action::Adjust(1)).unwrap();
    let mut game = state::Play::start(&e).unwrap();
    let key = |k, down| Event::Button(Button::Key(k), down);
    for k in [Key::Right, Key::Space] {
        game.input(key(k, true));
        game.input(key(k, false));
    }
    assert!(!game.advance(&e, 99).unwrap());
    assert!(game.advance(&e, 101).unwrap());
    assert_eq!(game.ticks, 2);
    assert_eq!(game.position(), [2, 1, 0]);
    assert_eq!(game.models()[1].rows[1].w, 2.);
    game.input(key(Key::Right, true));
    game.input(Event::Focus(false));
    assert!(!game.advance(&e, 5000).unwrap());
    game.step(&e).unwrap();
    assert_eq!(game.position(), [2, 1, 0]);
    assert_eq!(game.ticks, 3);
    game.pause(false);
    assert!(!game.advance(&e, 1).unwrap());
    assert_eq!(e.fields().unwrap()[..3], [1, 0, 0]);
    assert_eq!(std::fs::read(&path).unwrap(), original);
    assert_eq!(state::Play::start(&e).unwrap().position(), [1, 0, 0]);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn controls_reject_stale_writes_and_recover_invalid_profiles() {
    use state::controls::{Panel, Profile};
    let path = file();
    let editor = Editor::open(&path).unwrap();
    let config = path.with_extension("controls.json");
    let mut panel = Panel::open(&editor).unwrap();
    let click = Event::Button(Button::Mouse(1), true);
    panel.event(&editor, click, (400, 110)).unwrap();
    panel
        .event(
            &editor,
            Event::Button(Button::Controller(2, 7), true),
            (0, 0),
        )
        .unwrap();
    assert_eq!(panel.profile.buttons[0], Button::Controller(2, 7));
    std::fs::write(&config, b"bad").unwrap();
    assert!(panel.event(&editor, click, (400, 540)).is_err());
    assert_eq!(std::fs::read(&config).unwrap(), b"bad");
    let mut panel = Panel::open(&editor).unwrap();
    assert_eq!(panel.profile, Profile::default());
    panel.event(&editor, click, (400, 110)).unwrap();
    panel
        .event(&editor, Event::Button(Button::Mouse(3), true), (0, 0))
        .unwrap();
    assert!(panel.event(&editor, click, (400, 540)).unwrap());
    assert_eq!(
        Panel::open(&editor).unwrap().profile.buttons[0],
        Button::Mouse(3)
    );
    std::fs::remove_file(config).unwrap();
}

#[test]
#[ignore = "requires a graphics adapter"]
fn live_controls_pause_capture_and_resume_without_leaking_input() {
    let path = file();
    let mut e = Editor::open(&path).unwrap();
    let mut p = view::Preview::new().unwrap();
    let click = |p: &mut view::Preview, e: &mut Editor, x, y| {
        p.event(e, Event::Pointer(x, y)).unwrap();
        for down in [true, false] {
            p.event(e, Event::Button(Button::Mouse(1), down)).unwrap();
        }
    };
    click(&mut p, &mut e, 190, 615);
    let start = p.play.as_ref().unwrap().position();
    p.event(&mut e, Event::Button(Button::Key(Key::Right), true))
        .unwrap();
    click(&mut p, &mut e, 900, 430);
    let panel = p.frame(&e, "READY").unwrap();
    click(&mut p, &mut e, 400, 170);
    assert_ne!(p.frame(&e, "READY").unwrap(), panel);
    for down in [true, false] {
        p.event(&mut e, Event::Button(Button::Key(Key::W), down))
            .unwrap();
    }
    let trigger = Button::Axis(7, 5, true);
    click(&mut p, &mut e, 670, 170);
    let capturing = p.frame(&e, "READY").unwrap();
    for down in [true, false] {
        p.event(&mut e, Event::Button(trigger, down)).unwrap();
    }
    assert_ne!(p.frame(&e, "READY").unwrap(), capturing);
    click(&mut p, &mut e, 400, 540);
    assert!(!p.advance_play(&e, 200).unwrap());
    p.event(&mut e, Event::Button(Button::Key(Key::P), true))
        .unwrap();
    p.advance_play(&e, 100).unwrap();
    assert_eq!(p.play.as_ref().unwrap().position(), start);
    p.event(&mut e, Event::Button(Button::Key(Key::W), true))
        .unwrap();
    p.advance_play(&e, 100).unwrap();
    assert_eq!(p.play.as_ref().unwrap().position()[0], start[0] + 1);
    p.event(&mut e, Event::Button(Button::Key(Key::W), false))
        .unwrap();
    p.event(&mut e, Event::Button(trigger, true)).unwrap();
    p.advance_play(&e, 100).unwrap();
    assert_eq!(p.play.as_ref().unwrap().position()[0], start[0] + 2);
    assert!(!e.dirty());
    std::fs::remove_file(path.with_extension("controls.json")).unwrap();
}

#[test]
#[ignore = "requires a graphics adapter"]
fn play_routes_controls_and_restores_unsaved_scene_and_history() {
    let path = file();
    let mut e = Editor::open(&path).unwrap();
    e.apply(Action::Select(1)).unwrap();
    e.apply(Action::Adjust(1)).unwrap();
    let mut p = view::Preview::new().unwrap();
    let before = p.frame(&e, "READY").unwrap();
    let key = |k| Event::Button(Button::Key(k), true);
    p.event(&mut e, Event::Pointer(190, 615)).unwrap();
    p.event(&mut e, Event::Button(Button::Mouse(1), true))
        .unwrap();
    for k in [Key::S, Key::Q, Key::L, Key::Right] {
        p.event(&mut e, key(k)).unwrap();
    }
    p.advance_play(&e, 200).unwrap();
    assert_eq!(p.play.as_ref().unwrap().position(), [6, 0, 4]);
    p.event(&mut e, key(Key::P)).unwrap();
    let paused = p.frame(&e, "READY").unwrap();
    p.advance_play(&e, 500).unwrap();
    assert_eq!(paused, p.frame(&e, "READY").unwrap());
    p.event(&mut e, key(Key::Left)).unwrap();
    p.event(&mut e, key(Key::Enter)).unwrap();
    assert_eq!(p.play.as_ref().unwrap().ticks, 3);
    assert_eq!(p.play.as_ref().unwrap().position(), [5, 0, 4]);
    assert!(!p.event(&mut e, key(Key::Escape)).unwrap());
    assert!(p.play.is_none() && e.dirty() && !path.exists());
    assert_eq!(e.selected, 1);
    assert_eq!(before, p.frame(&e, "READY").unwrap());
    e.apply(Action::Undo).unwrap();
    assert_eq!(e.fields().unwrap()[0], 3);
    e.apply(Action::Redo).unwrap();
    assert_eq!(e.fields().unwrap()[0], 4);
}

#[test]
fn scene_watch_recovers_new_dependencies_and_rejects_failed_previews() {
    use std::{fs, time::Duration};
    let dir = file().with_extension("watch-scene");
    let assets = dir.join("assets");
    fs::create_dir_all(&assets).unwrap();
    let path = dir.join("scene.json");
    fs::write(&path, include_bytes!("../examples/editor/world.json")).unwrap();
    let mut e = Editor::open(&path).unwrap();
    let mut watch = state::Watch::default();
    let mut poll = |e: &mut Editor, ms, reject| {
        watch.poll(e, Duration::from_millis(ms), |_| {
            if reject {
                Err("preview failed".into())
            } else {
                Ok(())
            }
        })
    };
    assert!(!poll(&mut e, 0, false).unwrap());
    fs::remove_file(&path).unwrap();
    assert!(!poll(&mut e, 100, false).unwrap());
    assert!(poll(&mut e, 300, false).is_err());
    fs::write(&path, b"{").unwrap();
    assert!(!poll(&mut e, 400, false).unwrap());
    assert!(poll(&mut e, 600, false).is_err());
    assert!(e.world_recipe().is_some());
    let scene = br#"{"version":1,"nodes":[{"depth":0,"components":{"mesh":"new.gltf"}}]}"#;
    fs::write(&path, scene).unwrap();
    assert!(!poll(&mut e, 700, false).unwrap());
    assert!(poll(&mut e, 900, false).is_err());
    assert!(e.world_recipe().is_some());
    assert!(!poll(&mut e, 1000, false).unwrap());
    let model = assets.join("new.gltf");
    fs::write(
        &model,
        include_bytes!("../../vonk-render/examples/canopy.gltf"),
    )
    .unwrap();
    assert!(!poll(&mut e, 1100, false).unwrap());
    assert!(poll(&mut e, 1300, true).is_err());
    assert!(e.world_recipe().is_some());
    fs::write(
        &model,
        include_bytes!("../../vonk-render/examples/metal.gltf"),
    )
    .unwrap();
    assert!(!poll(&mut e, 1400, false).unwrap());
    assert!(poll(&mut e, 1600, false).unwrap());
    assert_eq!(e.mesh(0), Some("new.gltf"));
    assert!(!e.dirty());
    assert!(!poll(&mut e, 1800, false).unwrap());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
#[ignore = "requires a graphics adapter"]
fn automatic_reload_preserves_pixels_until_every_dependency_recovers() {
    let dir = file().with_extension("watch");
    let assets = dir.join("assets");
    std::fs::create_dir_all(&assets).unwrap();
    let path = dir.join("scene.json");
    let model = assets.join("tile.gltf");
    let canopy = include_bytes!("../../vonk-render/examples/canopy.gltf");
    let metal = include_bytes!("../../vonk-render/examples/metal.gltf");
    let scene =
        br#"{"version":1,"nodes":[{"depth":0,"components":{"mesh":"tile.gltf","name":"Panel"}}]}"#;
    std::fs::write(&model, canopy).unwrap();
    std::fs::write(&path, scene).unwrap();
    let mut e = Editor::open(&path).unwrap();
    let p = view::Preview::new().unwrap();
    let mut watch = state::Watch::default();
    let mut poll = |e: &mut Editor, ms| {
        watch.poll(e, std::time::Duration::from_millis(ms), |candidate| {
            p.viewport_pixels(candidate).map(drop)
        })
    };
    assert!(!poll(&mut e, 0).unwrap());
    let before = p.viewport_pixels(&e).unwrap();
    std::fs::write(&model, b"partial").unwrap();
    assert!(!poll(&mut e, 50).unwrap());
    std::fs::write(&model, metal).unwrap();
    assert!(!poll(&mut e, 120).unwrap());
    assert!(!poll(&mut e, 200).unwrap());
    assert!(poll(&mut e, 400).unwrap());
    let changed = p.viewport_pixels(&e).unwrap();
    assert_ne!(before, changed);
    for (i, bad) in [Some(&b"bad"[..]), None].into_iter().enumerate() {
        if let Some(bytes) = bad {
            std::fs::write(&model, bytes).unwrap();
        } else {
            std::fs::remove_file(&model).unwrap();
        }
        let t = 500 + i as u64 * 400;
        assert!(!poll(&mut e, t).unwrap());
        assert!(poll(&mut e, t + 250).is_err());
        assert_eq!(changed, p.viewport_pixels(&e).unwrap());
        assert!(!poll(&mut e, t + 300).unwrap());
    }
    std::fs::write(&model, canopy).unwrap();
    assert!(!poll(&mut e, 1400).unwrap());
    assert!(poll(&mut e, 1650).unwrap());
    assert_eq!(before, p.viewport_pixels(&e).unwrap());
    e.apply(Action::Adjust(1)).unwrap();
    let edited = p.viewport_pixels(&e).unwrap();
    std::fs::write(&path, include_bytes!("../examples/editor/world.json")).unwrap();
    assert!(!poll(&mut e, 1700).unwrap());
    assert!(poll(&mut e, 1950).is_err());
    assert!(e.dirty());
    assert_eq!(edited, p.viewport_pixels(&e).unwrap());
    e.apply(Action::Undo).unwrap();
    assert_eq!(before, p.viewport_pixels(&e).unwrap());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn asset_browser_validates_assignments_and_persists_history() {
    let dir = file().with_extension("project");
    let folder = dir.join("assets");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("broken.glb"), b"bad").unwrap();
    let mut json = include_bytes!("../../vonk-render/examples/canopy.gltf").to_vec();
    while !json.len().is_multiple_of(4) {
        json.push(b' ');
    }
    let mut glb = b"glTF".to_vec();
    for word in [2, (20 + json.len()) as u32, json.len() as u32] {
        glb.extend(word.to_le_bytes());
    }
    glb.extend(b"JSON");
    glb.extend(json);
    std::fs::write(folder.join("sample.GLB"), glb).unwrap();
    std::fs::write(
        folder.join("tile.gltf"),
        include_bytes!("../../vonk-render/examples/metal.gltf"),
    )
    .unwrap();
    std::fs::write(folder.join("ignore.txt"), b"").unwrap();
    let path = dir.join("scene.json");
    let mut e = Editor::open(&path).unwrap();
    let index = e
        .assets
        .names
        .iter()
        .position(|v| v == "tile.gltf")
        .unwrap();
    assert!(!e.assets.names.iter().any(|v| v == "ignore.txt"));
    let bad = e
        .assets
        .names
        .iter()
        .position(|v| v == "broken.glb")
        .unwrap();
    assert!(e.apply(Action::Assign(bad)).is_err());
    assert!(!e.dirty());
    let binary = e
        .assets
        .names
        .iter()
        .position(|v| v == "sample.GLB")
        .unwrap();
    e.apply(Action::Assign(binary)).unwrap();
    assert_eq!(e.mesh(0), Some("sample.GLB"));
    e.apply(Action::Undo).unwrap();
    e.apply(Action::Assign(index)).unwrap();
    assert_eq!(e.inspect().unwrap()["mesh"], "tile.gltf");
    e.apply(Action::Undo).unwrap();
    assert!(e.mesh(0).is_none());
    e.apply(Action::Redo).unwrap();
    e.apply(Action::Save).unwrap();
    let mut restored = Editor::open(&path).unwrap();
    assert_eq!(restored.mesh(0), Some("tile.gltf"));
    restored.apply(Action::Assign(0)).unwrap();
    assert!(restored.mesh(0).is_none());
    restored.apply(Action::Undo).unwrap();
    assert_eq!(restored.mesh(0), Some("tile.gltf"));
    std::fs::write(
        &path,
        std::fs::read_to_string(&path)
            .unwrap()
            .replace("tile.gltf", "../tile.gltf"),
    )
    .unwrap();
    assert!(restored.apply(Action::Load).is_err());
    assert_eq!(restored.mesh(0), Some("tile.gltf"));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
#[ignore = "requires a graphics adapter"]
fn imported_geometry_picking_camera_and_gizmo_history() {
    let path = file();
    let mut e = Editor::open(&path).unwrap();
    let mut preview = view::Preview::new().unwrap();
    let click = |e: &mut Editor, p: &mut view::Preview, x, y| {
        p.event(e, Event::Pointer(x, y)).unwrap();
        p.event(e, Event::Button(Button::Mouse(1), true)).unwrap();
        p.event(e, Event::Button(Button::Mouse(1), false)).unwrap();
    };
    click(&mut e, &mut preview, 48, 143);
    let original = preview.frame(&e, "READY").unwrap();
    click(&mut e, &mut preview, 48, 441);
    assert_eq!(e.mesh(1), Some("@canopy.gltf"));
    let imported = preview.frame(&e, "READY").unwrap();
    let colors = |frame: &[u8]| {
        let mut counts = [0, 0];
        for row in frame
            .as_chunks::<{ 3 * view::WIDTH as usize }>()
            .0
            .iter()
            .skip(100)
            .take(480)
        {
            for &[r, g, b] in row[768..2448].as_chunks::<3>().0 {
                counts[0] += usize::from(r > 100 && g < 16 && b < 16);
                counts[1] += usize::from(g > 50 && r < 16 && b < 16);
            }
        }
        counts
    };
    assert_eq!(colors(&original), [0, 0]);
    assert!(colors(&imported).into_iter().all(|n| n > 30));
    e.apply(Action::Select(0)).unwrap();
    let (x, y) = preview.center(&e, 1);
    click(&mut e, &mut preview, x, y);
    assert_eq!(e.selected, 1);
    let (hx, hy) = preview.handles(&e)[0];
    preview.event(&mut e, Event::Pointer(hx, hy)).unwrap();
    preview
        .event(&mut e, Event::Button(Button::Mouse(1), true))
        .unwrap();
    assert!(preview.dragging());
    preview.event(&mut e, Event::Pointer(hx + 22, hy)).unwrap();
    preview.event(&mut e, Event::Pointer(hx + 50, hy)).unwrap();
    preview
        .event(&mut e, Event::Button(Button::Mouse(1), false))
        .unwrap();
    assert!(e.fields().unwrap()[0] > 3);
    e.apply(Action::Undo).unwrap();
    assert_eq!(e.fields().unwrap()[0], 3);
    assert_eq!(preview.frame(&e, "READY").unwrap(), imported);
    e.apply(Action::Redo).unwrap();
    e.apply(Action::Save).unwrap();
    let mut reopened = Editor::open(&path).unwrap();
    reopened.apply(Action::Select(1)).unwrap();
    assert_eq!(e.inspect().unwrap(), reopened.inspect().unwrap());
    let start = preview.frame(&reopened, "READY").unwrap();
    preview
        .event(&mut reopened, Event::Button(Button::Key(Key::R), true))
        .unwrap();
    assert_ne!(preview.frame(&reopened, "READY").unwrap(), start);
    for key in [Key::M, Key::P, Key::Enter] {
        preview
            .event(&mut reopened, Event::Button(Button::Key(key), true))
            .unwrap();
    }
    assert_eq!(preview.frame(&reopened, "READY").unwrap(), start);
    assert!(!reopened.dirty());
    std::fs::remove_file(path).unwrap();
}

#[test]
#[ignore = "requires a graphics adapter"]
fn picking_uses_visible_depth_and_gizmos_edit_rotation_and_scale() {
    let path = file();
    std::fs::write(&path,r#"{"version":1,"nodes":[{"depth":0,"components":{}},{"depth":1,"components":{"position":[0,0,-1]}}]}"#).unwrap();
    let mut e = Editor::open(&path).unwrap();
    let mut p = view::Preview::new().unwrap();
    let drag = |p: &mut view::Preview, e: &mut Editor, button, x, y, dx, dy| {
        p.event(e, Event::Pointer(x, y)).unwrap();
        p.event(e, Event::Button(Button::Mouse(button), true))
            .unwrap();
        p.event(e, Event::Pointer(x + dx, y + dy)).unwrap();
        p.event(e, Event::Button(Button::Mouse(button), false))
            .unwrap();
    };
    drag(&mut p, &mut e, 1, 536, 340, 0, 0);
    assert_eq!(e.selected, 1);
    let before = p.center(&e, 1);
    drag(&mut p, &mut e, 2, 400, 300, 30, 20);
    assert_eq!(p.center(&e, 1), (before.0 + 30, before.1 + 20));
    drag(&mut p, &mut e, 3, 400, 300, 20, 20);
    assert_ne!(p.center(&e, 1), (before.0 + 30, before.1 + 20));
    assert!(!e.dirty());
    for (field, expected) in [(4, 15), (7, 110)] {
        e.apply(Action::Field(field)).unwrap();
        let (x, y) = p.handles(&e)[1];
        drag(&mut p, &mut e, 1, x, y, 0, -24);
        assert_eq!(e.fields().unwrap()[field], expected);
        e.apply(Action::Undo).unwrap();
        assert!(!e.dirty());
    }
    std::fs::remove_file(path).unwrap();
}

#[test]
fn hierarchy_and_reflected_edits_round_trip() {
    let path = file();
    let mut e = Editor::open(&path).unwrap();
    assert_eq!(e.rows(), [(0, "Village"), (1, "House"), (2, "Lamp")]);
    e.apply(Action::Select(1)).unwrap();
    assert_eq!(e.inspect().unwrap()["position"][0], 3);
    e.apply(Action::Adjust(1)).unwrap();
    assert_eq!(e.transforms()[2].rows[0].w, 4.);
    e.apply(Action::Field(5)).unwrap();
    e.apply(Action::Adjust(1)).unwrap();
    e.apply(Action::Field(6)).unwrap();
    e.apply(Action::Adjust(1)).unwrap();
    assert_eq!(e.inspect().unwrap()["rotation"][2], 15);
    assert_eq!(e.inspect().unwrap()["scale"][0], 110);
    e.apply(Action::Save).unwrap();
    assert!(!e.dirty());
    let saved = e.inspect().unwrap();
    e.apply(Action::Undo).unwrap();
    assert!(!e.inspect().unwrap().contains_key("scale"));
    e.apply(Action::Redo).unwrap();
    assert!(!e.dirty());
    e.apply(Action::Undo).unwrap();
    e.apply(Action::Adjust(-1)).unwrap();
    e.apply(Action::Redo).unwrap();
    assert_eq!(e.inspect().unwrap()["scale"][0], 90);
    e.apply(Action::Load).unwrap();
    e.apply(Action::Select(1)).unwrap();
    assert_eq!(saved, e.inspect().unwrap());
    e.apply(Action::Undo).unwrap();
    assert_eq!(saved, e.inspect().unwrap());
    std::fs::remove_file(path).unwrap();
}

#[test]
fn failed_reload_and_conflicting_save_preserve_state() {
    let path = file();
    let mut e = Editor::open(&path).unwrap();
    e.apply(Action::Adjust(1)).unwrap();
    let before = e.inspect().unwrap();
    for bad in [
        "{",
        r#"{"version":1,"nodes":[{"depth":0,"components":{"scale":[0,100,100]}}]}"#,
        r#"{"version":1,"nodes":[{"depth":0,"components":{"unknown":4}}]}"#,
    ] {
        std::fs::write(&path, bad).unwrap();
        assert!(e.apply(Action::Load).is_err());
        assert!(e.apply(Action::Save).is_err());
        assert_eq!(e.inspect().unwrap(), before);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), bad);
    }
    e.apply(Action::Undo).unwrap();
    assert!(!e.inspect().unwrap().contains_key("position"));
    std::fs::remove_file(path).unwrap();
}

#[test]
#[ignore = "requires a graphics adapter"]
fn properties_form_applies_one_undoable_change_and_cancel_discards_drafts() {
    use vonk_core::window::UiEvent::{Backspace, Platform, Tab, Text, Wheel};
    let path = file();
    let mut e = Editor::open(&path).unwrap();
    let mut preview = view::Preview::new().unwrap();
    let original = preview.frame(&e, "READY").unwrap();
    preview.ui_event(&mut e, &Tab(false)).unwrap();
    let form = preview.frame(&e, "READY").unwrap();
    assert_ne!(original, form);
    let key = |key| Platform(Event::Button(Button::Key(key), true));
    for event in [
        Text(" X".into()),
        Backspace,
        Text("East".into()),
        Tab(false),
        key(Key::Right),
        Platform(Event::Pointer(400, 200)),
        Wheel(3),
    ] {
        preview.ui_event(&mut e, &event).unwrap();
    }
    assert_ne!(form, preview.frame(&e, "READY").unwrap());
    assert_eq!(e.rows()[0].1, "Village");
    for event in [
        Event::Pointer(700, 539),
        Event::Button(Button::Mouse(1), true),
        Event::Button(Button::Mouse(1), false),
    ] {
        preview.event(&mut e, event).unwrap();
    }
    assert_eq!(e.rows()[0].1, "Village East");
    assert_eq!(e.fields().unwrap()[0], 1);
    e.apply(Action::Undo).unwrap();
    assert_eq!(e.rows()[0].1, "Village");
    assert_eq!(e.fields().unwrap()[0], 0);
    e.apply(Action::Redo).unwrap();
    for event in [Tab(false), Text(" West".into()), key(Key::Escape)] {
        preview.ui_event(&mut e, &event).unwrap();
    }
    e.apply(Action::Save).unwrap();
    let reopened = Editor::open(&path).unwrap();
    assert_eq!(reopened.rows()[0].1, "Village East");
    assert_eq!(reopened.fields().unwrap()[0], 1);
    std::fs::remove_file(path).unwrap();
}

#[test]
#[ignore = "requires a graphics adapter"]
fn timeline_authoring_scrub_mark_play_persist_and_restore() {
    use vonk_core::timeline::Channel;
    let path = file();
    let mut e = Editor::open(&path).unwrap();
    let mut p = view::Preview::new().unwrap();
    let original = e.transforms().to_vec();
    let first = p.cinematic(&e, 0).unwrap();
    let click = |e: &mut Editor, p: &mut view::Preview, x, y| {
        for event in [
            Event::Pointer(x, y),
            Event::Button(Button::Mouse(1), true),
            Event::Button(Button::Mouse(1), false),
        ] {
            p.event(e, event).unwrap();
        }
    };
    click(&mut e, &mut p, 60, 614);
    click(&mut e, &mut p, 50, 318);
    click(&mut e, &mut p, 536, 570);
    click(&mut e, &mut p, 50, 398);
    click(&mut e, &mut p, 50, 518);
    assert_eq!(e.timeline().unwrap().tracks[0].channel, Channel::Yaw);
    assert_eq!(e.timeline().unwrap().markers[0].time, 2000);
    assert_ne!(first, p.cinematic(&e, 2000).unwrap());
    click(&mut e, &mut p, 866, 288);
    click(&mut e, &mut p, 50, 398);
    let film = e.timeline().unwrap();
    let moved = e.animated_models(film, 2000).unwrap();
    assert_eq!(moved[1].rows[0].w, original[1].rows[0].w + 1.);
    assert_eq!(original, e.transforms());
    click(&mut e, &mut p, 50, 156);
    click(&mut e, &mut p, 50, 115);
    assert!(p.sequence.as_mut().unwrap().tick(&e, 2010).unwrap());
    assert_eq!(p.sequence.as_ref().unwrap().player.time(), 2010);
    let preview = p.frame(&e, "READY").unwrap();
    let shot = p.cinematic(&e, 2010).unwrap();
    for (row, image) in shot.as_chunks::<2240>().0.iter().enumerate() {
        let start = ((row + 68) * 1104 + 256) * 3;
        for (src, dst) in image
            .as_chunks::<4>()
            .0
            .iter()
            .zip(preview[start..start + 560 * 3].as_chunks::<3>().0)
        {
            assert_eq!(&src[..3], dst);
        }
    }
    e.apply(Action::Undo).unwrap();
    assert_eq!(e.timeline().unwrap().tracks.len(), 1);
    e.apply(Action::Redo).unwrap();
    e.apply(Action::Save).unwrap();
    let reopened = Editor::open(&path).unwrap();
    assert_eq!(reopened.timeline(), e.timeline());
    assert_eq!(
        p.cinematic(&e, 1500).unwrap(),
        p.cinematic(&reopened, 1500).unwrap()
    );
    std::fs::remove_file(path).unwrap();
}

#[test]
fn timeline_rejects_missing_targets_and_preserves_static_transforms() {
    let path = file();
    std::fs::write(&path, include_bytes!("../examples/editor/cinematic.json")).unwrap();
    let mut e = Editor::open(&path).unwrap();
    let film = e.timeline().unwrap().clone();
    let mid = e.animated_models(&film, 2000).unwrap();
    assert!((mid[1].rows[0].w + 1.45).abs() < 0.001);
    assert!((mid[2].rows[1].y + 1.305).abs() < 0.001);
    let mut bad = film.clone();
    bad.tracks[0].channel = vonk_core::timeline::Channel::Y(500);
    assert!(e.set_timeline(&bad).is_err());
    assert_eq!(e.timeline(), Some(&film));
    assert!(!e.dirty());
    std::fs::remove_file(path).unwrap();
}

#[test]
fn pointer_and_keyboard_share_editor_commands() {
    let mut e = Editor::open(&file()).unwrap();
    e.event(Event::Pointer(48, 143)).unwrap();
    e.event(Event::Button(Button::Mouse(1), true)).unwrap();
    assert_eq!(e.selected, 1);
    e.event(Event::Button(Button::Key(Key::Right), true))
        .unwrap();
    assert_eq!(e.inspect().unwrap()["position"][0], 4);
    e.event(Event::Button(Button::Key(Key::Q), true)).unwrap();
    assert_eq!(e.inspect().unwrap()["position"][0], 3);
    e.event(Event::Button(Button::Key(Key::W), true)).unwrap();
    assert_eq!(e.inspect().unwrap()["position"][0], 4);
    assert!(e.event(Event::Quit).is_err());
    assert!(e.event(Event::Quit).unwrap());
}

#[test]
fn reload_confirmation_and_invalid_scales_preserve_edits() {
    let path = file();
    let mut e = Editor::open(&path).unwrap();
    e.apply(Action::Save).unwrap();
    e.event(Event::Pointer(880, 410)).unwrap();
    e.event(Event::Button(Button::Mouse(1), true)).unwrap();
    assert_eq!(e.field, 6);
    e.event(Event::Pointer(870, 545)).unwrap();
    for _ in 0..9 {
        e.event(Event::Button(Button::Mouse(1), true)).unwrap();
    }
    assert!(e.event(Event::Button(Button::Mouse(1), true)).is_err());
    assert_eq!(e.fields().unwrap()[6], 10);
    let load = Event::Button(Button::Key(Key::L), true);
    assert!(e.event(load).is_err());
    assert!(e.dirty());
    e.event(load).unwrap();
    assert!(!e.dirty());
    assert_eq!(e.fields().unwrap()[6], 100);
    std::fs::remove_file(path).unwrap();
}

#[test]
#[ignore = "requires a graphics adapter"]
fn preview_tracks_edits_and_restores_exact_pixels() {
    let mut e = Editor::open(&file()).unwrap();
    let renderer = view::Preview::new().unwrap();
    let before = renderer.frame(&e, "READY").unwrap();
    let outline = vonk_core::text::OutlineFont::decode(vonk_core::text::ABEL).unwrap();
    let mut banner = vonk_core::render::Canvas::new(260, 60).unwrap();
    use vonk_core::render::Color;
    banner.clear(Color::rgb(27, 34, 44));
    outline
        .layout("VONK", 32)
        .unwrap()
        .draw(&mut banner, 20, 14, Color::rgb(115, 236, 205));
    outline.layout("SCENE EDITOR", 24).unwrap().draw(
        &mut banner,
        100,
        18,
        Color::rgb(230, 239, 244),
    );
    for (row, expected) in before
        .as_chunks::<{ 3 * view::WIDTH as usize }>()
        .0
        .iter()
        .zip(banner.pixels().as_chunks::<780>().0)
    {
        assert_eq!(&row[..780], expected);
    }
    e.apply(Action::Adjust(1)).unwrap();
    let after = renderer.frame(&e, "READY").unwrap();
    let viewport = |rgb: &[u8]| {
        rgb.as_chunks::<{ 3 * view::WIDTH as usize }>()
            .0
            .iter()
            .skip(80)
            .take(450)
            .flat_map(|row| row[3 * 260..3 * 810].iter().copied())
            .collect::<Vec<_>>()
    };
    assert_ne!(viewport(&before), viewport(&after));
    e.apply(Action::Undo).unwrap();
    assert_eq!(before, renderer.frame(&e, "READY").unwrap());
    if std::env::var("SDL_VIDEODRIVER").as_deref() == Ok("dummy") {
        let mut window =
            vonk_core::window::Window::new("editor smoke", view::WIDTH, view::HEIGHT).unwrap();
        window.present(&before).unwrap();
        window.present(&after).unwrap();
    }
}
#[path = "../examples/editor/assets.rs"]
mod assets;

#[test]
fn graph_execution_and_descendant_motion_are_one_undoable_change() {
    let path = file();
    std::fs::write(&path, include_bytes!("../examples/editor/scripted.json")).unwrap();
    let mut e = Editor::open(&path).unwrap();
    let original = e.inspect().unwrap();
    let before = e.transforms().to_vec();
    e.run_graph("Run").unwrap();
    assert_eq!(e.fields().unwrap()[1], 1);
    assert_ne!(before[1], e.transforms()[1]);
    e.apply(Action::Undo).unwrap();
    assert_eq!(e.inspect().unwrap(), original);
    assert_eq!(e.transforms(), before);
    assert!(!e.dirty());
    e.apply(Action::Redo).unwrap();
    e.apply(Action::Save).unwrap();
    let mut reopened = Editor::open(&path).unwrap();
    reopened.run_graph("Run").unwrap();
    assert_eq!(reopened.fields().unwrap()[1], 2);
    let mut bad = reopened.graph().unwrap().clone();
    bad.nodes[0].next = Some(999);
    assert!(reopened.set_graph(&bad).is_err());
    assert_eq!(reopened.fields().unwrap()[1], 2);
    std::fs::remove_file(path).unwrap();
}

#[test]
#[ignore = "requires a graphics adapter"]
fn author_wire_edit_run_and_save_from_graph_panel() {
    fn click(p: &mut view::Preview, e: &mut Editor, x: i32, y: i32) {
        p.event(e, Event::Pointer(x, y)).unwrap();
        for pressed in [true, false] {
            p.event(e, Event::Button(Button::Mouse(1), pressed))
                .unwrap();
        }
    }
    let path = file();
    let mut e = Editor::open(&path).unwrap();
    let mut p = view::Preview::new().unwrap();
    let before = p.frame(&e, "READY").unwrap();
    click(&mut p, &mut e, 500, 24);
    let blank = p.frame(&e, "READY").unwrap();
    for row in [0, 2, 9, 6] {
        click(&mut p, &mut e, 900, 106 + 35 * row);
    }
    for (x, target) in [(184, 250), (388, 460)] {
        click(&mut p, &mut e, x, 110);
        click(&mut p, &mut e, target, 110);
    }
    assert_ne!(p.frame(&e, "READY").unwrap(), blank);
    p.event(&mut e, Event::Pointer(470, 125)).unwrap();
    p.event(&mut e, Event::Button(Button::Mouse(1), true))
        .unwrap();
    p.event(&mut e, Event::Pointer(450, 225)).unwrap();
    p.event(&mut e, Event::Button(Button::Mouse(1), false))
        .unwrap();
    assert_eq!(e.graph().unwrap().nodes[2].at, [412, 190]);
    click(&mut p, &mut e, 900, 491);
    assert_eq!(e.fields().unwrap()[1], 1);
    click(&mut p, &mut e, 880, 24);
    click(&mut p, &mut e, 500, 24);
    let after = p.frame(&e, "READY").unwrap();
    let viewport = |rgb: &[u8]| {
        rgb.as_chunks::<3312>().0[100..580]
            .iter()
            .flat_map(|row| row[768..2448].iter().copied())
            .collect::<Vec<_>>()
    };
    assert_ne!(viewport(&before), viewport(&after));
    let copy = Editor::open(&path).unwrap();
    assert_eq!(copy.graph(), e.graph());
    assert_eq!(copy.fields().unwrap()[1], 1);
    std::fs::remove_file(path).unwrap();
}
