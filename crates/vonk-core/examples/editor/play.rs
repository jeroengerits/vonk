use super::controls::{Panel, Profile};
use super::layout::{Kind, Layout};
use super::{Editor, Event, Graph, Key, Matrix4, Result, Scene, dispatch};
use vonk_core::script::{Op, Payload, dispatch_with_payload};
use vonk_core::{
    input::Button,
    ui::widgets::{Change, Input, Ui, Widget},
    window::UiEvent,
};

#[derive(PartialEq)]
enum Command {
    Key(Key),
    Widget(usize, Payload),
}

const TICK_MS: u32 = 100;

pub struct Play {
    pub profile: Profile,
    bindings: vonk_core::input::Input<Key>,
    held_order: Vec<Key>,
    scene: Scene,
    actor: usize,
    taps: Vec<Command>,
    pub layout: Layout,
    pub widgets: Vec<Ui>,
    pointer: (i32, i32),
    capture: Option<usize>,
    focus: Option<usize>,
    elapsed: u32,
    pub ticks: u64,
    pub paused: bool,
}

fn listens(scene: &Scene, index: usize, event: &str) -> bool {
    scene
        .world
        .get::<Graph>(scene.entities[index])
        .is_some_and(|g| {
            g.nodes
                .iter()
                .any(|n| matches!(&n.op,Op::Event(name) if name==event))
        })
}

impl Play {
    pub fn apply_controls(&mut self, profile: Profile) {
        self.pause(true);
        self.bindings = profile.mappings();
        self.profile = profile;
    }
    pub fn start(editor: &Editor) -> Result<Self> {
        let scene = Scene::build(&editor.registry, editor.scene.document.clone())?;
        let profile = Panel::open(editor)?.profile;
        let layout = editor.layout();
        let widgets = (0..layout.items.len())
            .map(|i| layout.widget(i))
            .collect::<Result<Vec<_>>>()?;
        Ok(Self {
            layout,
            widgets,
            pointer: (-1, -1),
            capture: None,
            focus: None,
            bindings: profile.mappings(),
            held_order: Vec::new(),
            profile,
            scene,
            actor: editor.selected,
            taps: Vec::new(),
            elapsed: 0,
            ticks: 0,
            paused: false,
        })
    }

    pub fn models(&self) -> &[Matrix4] {
        &self.scene.models
    }
    pub fn position(&self) -> [i32; 3] {
        self.scene
            .world
            .get::<[i32; 3]>(self.scene.entities[self.actor])
            .copied()
            .unwrap_or_default()
    }

    pub fn pause(&mut self, paused: bool) {
        self.paused = paused;
        self.elapsed = 0;
        self.bindings.clear();
        self.held_order.clear();
        self.taps.clear();
        self.blur();
    }

    fn blur(&mut self) {
        if let Some(i) = self.focus.take() {
            self.widgets[i].input(Input::Blur);
        }
        self.capture = None;
    }

    fn notify(&mut self, i: usize, input: Input<'_>) {
        let change = self.widgets[i].input(input);
        if self.taps.len() >= 64 {
            return;
        }
        let payload = match (change, self.widgets[i].widget(i as u32)) {
            (Some(Change::Click(_)), Some(Widget::Button(..))) => Payload::Trigger,
            (Some(Change::Edited(_)), Some(Widget::Slider(.., value))) => Payload::Slider(*value),
            (Some(Change::Submit(_)), Some(Widget::Text(_, s, _))) => Payload::Text(s.clone()),
            _ => return,
        };
        self.taps.push(Command::Widget(i, payload));
    }

    pub fn ui_input(&mut self, event: &UiEvent) {
        if self.paused {
            return;
        }
        if let Some(i) = self.focus
            && self.layout.items[i].kind == Kind::Text
        {
            match event {
                UiEvent::Text(s) => self.notify(i, Input::Insert(s)),
                UiEvent::Backspace => self.notify(i, Input::Backspace),
                _ => {}
            }
        }
    }

    pub fn typing(&self) -> bool {
        self.focus
            .is_some_and(|i| self.layout.items[i].kind == Kind::Text)
    }

    fn route(&mut self, event: Event) -> bool {
        if let Event::Pointer(x, y) = event {
            self.pointer = (x, y);
        }
        if self.paused {
            return false;
        }
        let (x, y) = self.pointer;
        if matches!(event, Event::Button(Button::Mouse(1), true)) {
            self.blur();
            self.capture = (0..self.layout.items.len())
                .rev()
                .find(|&i| {
                    let [a, b, w, h] = self.layout.bounds(i);
                    self.layout.items[i].kind != Kind::Label
                        && (256 + a..256 + a + w).contains(&x)
                        && (100 + b..100 + b + h).contains(&y)
                })
                .filter(|&i| self.layout.items[i].event.is_some());
            self.focus = self.capture;
        }
        if let Some(i) = self.capture {
            let [a, b, _, _] = self.layout.bounds(i);
            let (x, y) = (x.saturating_sub(256 + a), y.saturating_sub(100 + b));
            match event {
                Event::Pointer(..) => {
                    self.notify(i, Input::Move(x, y));
                    return true;
                }
                Event::Button(Button::Mouse(1), true) => {
                    self.notify(i, Input::Down(x, y));
                    return true;
                }
                Event::Button(Button::Mouse(1), false) => {
                    self.capture = None;
                    self.notify(i, Input::Up(x, y));
                    if !self.typing() {
                        self.blur();
                    }
                    return true;
                }
                _ => {}
            }
        }
        if self.typing()
            && let Event::Button(Button::Key(key), true) = event
        {
            if let Some(i) = self.focus {
                match key {
                    Key::Enter => {
                        self.notify(i, Input::Activate);
                        self.blur();
                    }
                    Key::Left => self.notify(i, Input::Left),
                    Key::Right => self.notify(i, Input::Right),
                    _ => {}
                }
            }
            return true;
        }
        false
    }

    pub fn input(&mut self, event: Event) {
        if self.route(event) {
            return;
        }
        match event {
            Event::Focus(false) => {
                self.pointer = (-1, -1);
                self.pause(true);
            }
            Event::Button(button, down) => {
                if !down {
                    self.bindings.release(button);
                    self.held_order.retain(|&key| self.bindings.held(key));
                } else if self.bindings.press(button) {
                    for key in self.bindings.tick() {
                        if !matches!(key, Key::Space | Key::R) {
                            self.held_order.push(key);
                        }
                        if self.taps.len() < 64 {
                            self.taps.push(Command::Key(key));
                        }
                    }
                }
            }
            _ => {}
        }
    }

    pub fn advance(&mut self, editor: &Editor, ms: u32) -> Result<bool> {
        if self.paused {
            return Ok(false);
        }
        self.elapsed += ms.min(250);
        let before = self.ticks;
        while self.elapsed >= TICK_MS {
            self.elapsed -= TICK_MS;
            self.update(editor)?;
        }
        Ok(self.ticks != before)
    }

    pub fn step(&mut self, editor: &Editor) -> Result<()> {
        if self.paused {
            self.update(editor)?;
        }
        Ok(())
    }

    fn update(&mut self, editor: &Editor) -> Result<()> {
        for &k in &self.held_order {
            if !self.taps.contains(&Command::Key(k)) {
                self.taps.push(Command::Key(k));
            }
        }
        if (!self.taps.is_empty()
            || (0..self.scene.entities.len()).any(|i| listens(&self.scene, i, "Tick")))
            && let Err(err) = self.simulate(editor)
        {
            self.pause(true);
            return Err(err);
        }
        self.taps.clear();
        self.ticks = self.ticks.saturating_add(1);
        Ok(())
    }

    fn simulate(&mut self, editor: &Editor) -> Result<()> {
        let mut next = Scene::build(&editor.registry, self.scene.document.clone())?;
        let actor = next.entities[self.actor];
        for command in &self.taps {
            let key = match command {
                Command::Key(key) => *key,
                Command::Widget(i, payload) => {
                    if let Some(name) = &self.layout.items[*i].event
                        && listens(&next, 0, name)
                    {
                        dispatch_with_payload(&mut next.world, next.entities[0], name, payload)?;
                    }
                    continue;
                }
            };
            let (axis, delta) = match key {
                Key::Left => (0, -1),
                Key::Right => (0, 1),
                Key::Up => (2, -1),
                Key::Down => (2, 1),
                Key::Space | Key::R => {
                    let name = if key == Key::Space { "Run" } else { "Reset" };
                    if listens(&next, self.actor, name) {
                        dispatch(&mut next.world, actor, name)?;
                    }
                    continue;
                }
                _ => continue,
            };
            let mut pos = next
                .world
                .get::<[i32; 3]>(actor)
                .copied()
                .unwrap_or_default();
            pos[axis] = pos[axis].checked_add(delta).ok_or("position overflow")?;
            next.world.insert(actor, pos)?;
        }
        for (i, &entity) in next.entities.iter().enumerate() {
            if listens(&next, i, "Tick") {
                dispatch(&mut next.world, entity, "Tick")?;
            }
        }
        let document = editor.registry.capture(&next.world, next.entities[0])?;
        self.scene = Scene::build(&editor.registry, document)?;
        Ok(())
    }
}
