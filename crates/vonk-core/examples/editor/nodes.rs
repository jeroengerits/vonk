use super::{
    ACTIVE, Button, Canvas, Color, Editor, Event, Font, GOLD, Key, MINT, MUTED, PANEL, Result,
    WHITE,
};
use vonk_core::script::{Axis, Datum, Graph, Node, Op};
use vonk_core::window::UiEvent;

const FALSE: Color = Color::rgb(255, 136, 127);
const BLUE: Color = Color::rgb(123, 183, 255);
const MENU: [&str; 12] = [
    "EVENT",
    "READ",
    "SET",
    "ADD",
    "LESS",
    "BRANCH",
    "WRITE",
    "VARIABLE",
    "MINUS",
    "PLUS",
    "DELETE",
    "RUN EVENT",
];

#[derive(Default)]
pub struct Panel {
    literal: Option<String>,
    selected: usize,
    link: Option<(usize, bool)>,
    drag: Option<(usize, [i32; 2], [i32; 2])>,
}

fn blank() -> Graph {
    Graph {
        version: 1,
        variables: vec![Datum::Int(0), Datum::Int(0), Datum::Bool(false)],
        nodes: vec![],
    }
}

fn label(op: &Op) -> (&'static str, String, Color) {
    match op {
        Op::Event(name) => ("EVENT", name.to_uppercase(), GOLD),
        Op::Slider(i) => ("SLIDER", format!("VALUE TO V{i}"), BLUE),
        Op::TextEquals(s, b) => ("TEXT EQ", format!("V{b} = {s}"), BLUE),
        Op::Read(axis, i) => ("READ", format!("{axis:?} TO V{i}"), BLUE),
        Op::Write(axis, i) => ("WRITE", format!("V{i} TO {axis:?}"), BLUE),
        Op::Add(i, n) => ("ADD", format!("V{i} + {n}"), MINT),
        Op::Set(i, n) => ("SET", format!("V{i} = {n}"), MINT),
        Op::Less(i, n, b) => ("LESS", format!("V{i} < {n} TO V{b}"), MINT),
        Op::Branch(i) => ("BRANCH", format!("V{i}    T   F"), GOLD),
    }
}

fn shift(op: &mut Op, step: i32, variable: bool, vars: &[Datum]) {
    let cycle = |i: &mut usize, flag: bool| {
        for offset in 1..=vars.len() {
            let j = (*i + offset) % vars.len();
            if matches!(vars[j], Datum::Bool(_)) == flag {
                *i = j;
                break;
            }
        }
    };
    match op {
        Op::Read(a, i) | Op::Write(a, i) => {
            if variable {
                cycle(i, false)
            } else {
                *a = [Axis::X, Axis::Y, Axis::Z][(*a as usize + if step > 0 { 1 } else { 2 }) % 3];
            }
        }
        Op::Less(i, n, _) | Op::Set(i, n) | Op::Add(i, n) => {
            if variable {
                cycle(i, false)
            } else {
                *n = n.saturating_add(step);
            }
        }
        Op::Branch(i) => cycle(i, true),
        Op::Slider(i) => cycle(i, false),
        Op::TextEquals(_, b) => cycle(b, true),
        Op::Event(name) => *name = if name == "Run" { "Reset" } else { "Run" }.into(),
    }
}

fn wire(canvas: &mut Canvas, from: [i32; 2], to: [i32; 2], color: Color) {
    let [x, y] = from;
    let [u, v] = to;
    if u > x && v == y {
        canvas.rect(x, y, x.abs_diff(u), 2, color);
        return;
    }
    let mid = if u > x { (x + u) / 2 } else { x + 16 };
    let bend = if v > y { v - 50 } else { v + 58 };
    let points = [
        [x, y],
        [mid, y],
        [mid, bend],
        [u - 14, bend],
        [u - 14, v],
        [u, v],
    ];
    for pair in points.windows(2) {
        let [[a, b], [c, d]] = [pair[0], pair[1]];
        canvas.rect(
            a.min(c),
            b.min(d),
            a.abs_diff(c) + 2,
            b.abs_diff(d) + 2,
            color,
        );
    }
}

impl Panel {
    pub fn dragging(&self) -> bool {
        self.drag.is_some() || self.literal.is_some()
    }

    pub fn edit_literal(&mut self, e: &mut Editor, event: &UiEvent) -> Result<bool> {
        let Some(s) = &mut self.literal else {
            return Ok(false);
        };
        match event {
            UiEvent::Text(input) => {
                let remaining = 32 - s.chars().count();
                s.extend(input.chars().filter(|ch| !ch.is_control()).take(remaining));
            }
            UiEvent::Backspace => {
                s.pop();
            }
            UiEvent::Platform(Event::Button(Button::Key(Key::Enter), true)) => {
                let mut graph = e.graph().cloned().ok_or("missing graph")?;
                let Some(Node {
                    op: Op::TextEquals(value, _),
                    ..
                }) = graph.nodes.get_mut(self.selected)
                else {
                    return Err("missing text comparison".into());
                };
                value.clone_from(s);
                e.set_graph(&graph)?;
                self.literal = None;
            }
            UiEvent::Platform(Event::Button(Button::Key(Key::Escape), true)) => self.literal = None,
            UiEvent::Platform(Event::Quit | Event::Focus(false)) => {
                self.literal = None;
                return Ok(false);
            }
            _ => {}
        }
        Ok(true)
    }
    fn at(&self, index: usize, node: &Node) -> [i32; 2] {
        if let Some((i, _, at)) = self.drag
            && i == index
        {
            return at;
        }
        [node.at[0].clamp(20, 666), node.at[1].clamp(80, 480)]
    }
    fn command(&mut self, e: &mut Editor, command: usize) -> Result<()> {
        let mut g = e.graph().cloned().unwrap_or_else(blank);
        self.link = None;
        if command < 7 || matches!(command, 12 | 13) {
            let op = match command {
                0 => Op::Event(
                    if g.nodes
                        .iter()
                        .any(|n| matches!(&n.op,Op::Event(s) if s=="Run"))
                    {
                        "Reset"
                    } else {
                        "Run"
                    }
                    .into(),
                ),
                1 => Op::Read(Axis::Y, 0),
                2 => Op::Set(0, 0),
                3 => Op::Add(0, 1),
                4 => Op::Less(0, 3, 2),
                5 => Op::Branch(2),
                12 => Op::Slider(0),
                13 => Op::TextEquals(String::new(), 2),
                _ => Op::Write(Axis::Y, 0),
            };
            let at = (0..16)
                .map(|i| [24 + 204 * (i % 4), 90 + 124 * (i / 4)])
                .find(|p| {
                    g.nodes
                        .iter()
                        .all(|n| n.at[0].abs_diff(p[0]) >= 170 || n.at[1].abs_diff(p[1]) >= 76)
                })
                .ok_or("Move nodes to free a slot")?;
            let index = g.nodes.len();
            g.nodes.push(Node {
                at,
                op,
                next: None,
                otherwise: None,
            });
            e.set_graph(&g)?;
            self.selected = index;
            return Ok(());
        } else if command == 11 {
            let name = match g.nodes.get(self.selected).map(|n| &n.op) {
                Some(Op::Event(name)) => name.as_str(),
                _ => "Run",
            };
            return e.run_graph(name);
        } else if command == 10 && self.selected < g.nodes.len() {
            g.nodes.remove(self.selected);
            for n in &mut g.nodes {
                for link in [&mut n.next, &mut n.otherwise] {
                    *link = link.and_then(|i| {
                        if i == self.selected {
                            None
                        } else {
                            Some(i - usize::from(i > self.selected))
                        }
                    });
                }
            }
            self.selected = self.selected.saturating_sub(1);
        } else if let Some(n) = g.nodes.get_mut(self.selected) {
            shift(
                &mut n.op,
                if command == 8 { -1 } else { 1 },
                command == 7,
                &g.variables,
            );
        } else {
            return Err("Select a node".into());
        }
        e.set_graph(&g)
    }

    pub fn event(&mut self, e: &mut Editor, event: Event, (x, y): (i32, i32)) -> Result<bool> {
        match event {
            Event::Pointer(px, py) => {
                if px < 0 || py < 0 {
                    self.drag = None;
                } else if let Some((_, offset, at)) = &mut self.drag {
                    *at = [
                        (px - offset[0]).clamp(20, 666),
                        (py - offset[1]).clamp(80, 480),
                    ];
                }
                return e.event(event);
            }
            Event::Button(Button::Mouse(1), false) => {
                if let Some((i, _, at)) = self.drag.take()
                    && let Some(mut g) = e.graph().cloned()
                    && let Some(n) = g.nodes.get_mut(i)
                {
                    n.at = at;
                    e.set_graph(&g)?;
                }
            }
            Event::Button(Button::Mouse(1), true) if y >= 60 => {
                if (612..844).contains(&x) && (562..596).contains(&y) {
                    self.command(e, if x < 728 { 12 } else { 13 })?;
                    return Ok(false);
                }
                if (864..1088).contains(&x) && (94..514).contains(&y) {
                    self.command(e, usize::try_from((y - 94) / 35)?)?;
                    return Ok(false);
                }
                let Some(mut g) = e.graph().cloned() else {
                    return Ok(false);
                };
                let hit = g.nodes.iter().enumerate().rev().find_map(|(i, n)| {
                    let [a, b] = self.at(i, n);
                    ((a - 8..=a + 168).contains(&x) && (b..b + 76).contains(&y))
                        .then_some((i, a, b))
                });
                if let Some((source, no)) = self.link.take() {
                    let n = g.nodes.get_mut(source).ok_or("Missing source")?;
                    let output = if no { &mut n.otherwise } else { &mut n.next };
                    *output = hit.map(|h| h.0);
                    e.set_graph(&g)?;
                } else if let Some((i, a, b)) = hit {
                    self.selected = i;
                    if x >= a + 146 {
                        self.link =
                            Some((i, y >= b + 39 && matches!(g.nodes[i].op, Op::Branch(_))));
                    } else if y >= b + 36
                        && let Op::TextEquals(s, _) = &g.nodes[i].op
                    {
                        self.literal = Some(s.clone());
                    } else {
                        self.drag = Some((i, [x - a, y - b], [a, b]));
                    }
                }
            }
            Event::Button(Button::Key(Key::Enter), true) => self.command(e, 11)?,
            Event::Button(Button::Key(Key::Left | Key::Right), true) => self.command(
                e,
                if matches!(event, Event::Button(Button::Key(Key::Left), _)) {
                    8
                } else {
                    9
                },
            )?,
            Event::Button(Button::Key(Key::Space), true) => self.command(e, 7)?,
            Event::Button(Button::Mouse(3), true) => {
                self.link = None;
                self.drag = None;
            }
            Event::Button(Button::Key(Key::Up | Key::Down), true) => {}
            Event::Button(Button::Key(_), true)
            | Event::Button(Button::Mouse(1), true)
            | Event::Focus(false)
            | Event::Quit => {
                self.link = None;
                self.drag = None;
                return e.event(event);
            }
            _ => {}
        }
        Ok(false)
    }

    pub fn draw(&self, ui: &mut Canvas, font: &Font, e: &Editor, status: &str) {
        let text = |ui: &mut Canvas, s: &str, x, y, color| font.draw(ui, s, x, y, 2, color);
        ui.rect(0, 60, 1104, 540, Color::rgb(15, 20, 28));
        for x in (12..846).step_by(20) {
            for y in (70..566).step_by(20) {
                ui.disk(x, y, 1, PANEL);
            }
        }
        ui.rect(850, 64, 254, 530, PANEL);
        let name = e.rows()[e.selected]
            .1
            .chars()
            .take(17)
            .collect::<String>()
            .to_ascii_uppercase();
        text(ui, &name, 870, 72, MUTED);
        for (i, s) in MENU.iter().enumerate() {
            let y = 94 + 35 * i as i32;
            ui.rect(864, y, 224, 31, ACTIVE);
            text(ui, s, 878, y + 8, if i == 11 { GOLD } else { WHITE });
        }
        let blank = blank();
        let g = e.graph().unwrap_or(&blank);
        for (i, v) in g.variables.iter().take(3).enumerate() {
            let value = match v {
                Datum::Int(n) => format!("INT {n}"),
                Datum::Bool(b) => format!("BOOL {b}").to_uppercase(),
            };
            text(ui, &format!("V{i} {value}"), 865, 520 + i as i32 * 24, MINT);
        }
        if g.nodes.is_empty() {
            text(ui, "ADD AN EVENT TO START", 254, 260, GOLD);
        }
        for (i, n) in g.nodes.iter().enumerate() {
            let [x, y] = self.at(i, n);
            for (dest, dy, color) in [(n.next, 20, MINT), (n.otherwise, 56, FALSE)] {
                if let Some(j) = dest {
                    let [u, v] = self.at(j, &g.nodes[j]);
                    wire(ui, [x + 160, y + dy], [u, v + 20], color);
                }
            }
        }
        for (i, n) in g.nodes.iter().enumerate() {
            let [x, y] = self.at(i, n);
            let (title, details, color) = label(&n.op);
            if self.selected == i {
                ui.rect(x - 3, y - 3, 166, 82, GOLD);
            }
            ui.rect(x, y, 160, 76, PANEL);
            ui.rect(x, y, 160, 36, ACTIVE);
            text(ui, &format!("{i} {title}"), x + 10, y + 10, color);
            text(
                ui,
                &details.chars().take(12).collect::<String>(),
                x + 10,
                y + 48,
                WHITE,
            );
            if !matches!(n.op, Op::Event(_)) {
                ui.disk(x, y + 20, 6, WHITE);
            }
            ui.disk(x + 160, y + 20, 7, MINT);
            if matches!(n.op, Op::Branch(_)) {
                ui.disk(x + 160, y + 56, 7, FALSE);
            }
        }
        for (x, name) in [(612, "SLIDER"), (728, "TEXT EQ")] {
            ui.rect(x, 562, 112, 34, ACTIVE);
            text(ui, name, x + 10, 572, BLUE);
        }
        text(
            ui,
            if self.link.is_some() {
                "TARGET OR EMPTY TO UNLINK   RIGHT CLICK CANCEL"
            } else {
                "DRAG NODE   CLICK OUTPUT THEN TARGET   ENTER RUN"
            },
            18,
            573,
            MUTED,
        );
        if let Some(s) = &self.literal {
            text(
                ui,
                &format!("TEXT: {s}   ENTER APPLY   ESC CANCEL"),
                18,
                610,
                GOLD,
            );
            return;
        }
        text(
            ui,
            &status.chars().take(87).collect::<String>().to_uppercase(),
            18,
            610,
            MINT,
        );
    }
}
