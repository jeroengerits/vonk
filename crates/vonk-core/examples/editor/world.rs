use super::{
    ACTIVE, Button, Canvas, Editor, Event, Font, GOLD, GpuVertex, IndexedMesh, Key, LitVertex,
    MINT, MUTED, Result, WHITE,
};
use vonk_core::procedural::{Graph, Node};

pub fn mesh(graph: &Graph) -> Result<IndexedMesh> {
    let field = graph.generate()?;
    let (width, depth) = field.dimensions();
    let scale = 6. * ((width.max(depth) - 1) / 64) as f32;
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    for (i, &height) in field.samples().iter().enumerate() {
        let (x, z) = (i % width, i / width);
        let (dx, dz) = field
            .slope(x as f64, z as f64)
            .ok_or("missing terrain sample")?;
        let h = height.clamp(-0.15, 1.);
        let color = if h < 0. {
            [0.025, 0.35 + h, 0.57 + h]
        } else if h < 0.07 {
            [0.98, 0.75, 0.4]
        } else if h < 0.34 {
            [0.15, 0.58, 0.25]
        } else if h < 0.49 {
            [0.35, 0.44, 0.25]
        } else {
            [0.91, 0.94, 1.]
        };
        vertices.push(LitVertex {
            vertex: GpuVertex {
                position: [
                    (x as f32 - (width / 2) as f32) / scale,
                    h * 4.,
                    (z as f32 - (depth / 2) as f32) / scale,
                ],
                color,
            },
            normal: if height <= -0.15 {
                [0., 1., 0.]
            } else {
                [-dx as f32 * (4. * scale), 1., -dz as f32 * (4. * scale)]
            },
            uv: [0.; 2],
        });
        if x + 1 < width && z + 1 < depth {
            let a = i as u32;
            let b = a + width as u32;
            indices.extend([a, b, b + 1, a, b + 1, a + 1]);
        }
    }
    Ok(IndexedMesh::lit(vertices, indices)?)
}

fn inputs(node: Node) -> [Option<usize>; 2] {
    match node {
        Node::Mix { a, b, .. } | Node::Join { a, b, .. } => [Some(a), Some(b)],
        Node::Terrace { input, .. } => [Some(input), None],
        _ => [None, None],
    }
}

fn parameter(node: &mut Node) -> (&'static str, &mut u8, u8, u8) {
    match node {
        Node::Noise { frequency } => ("FREQUENCY", frequency, 1, 16),
        Node::Island { radius } => ("RADIUS", radius, 1, 64),
        Node::Mix { percent, .. } => ("WEIGHT %", percent, 0, 100),
        Node::Terrace { steps, .. } => ("STEPS", steps, 1, 32),
        Node::Join { blend, .. } => ("BLEND", blend, 1, 16),
    }
}

const BUTTONS: [&str; 10] = [
    "SEED",
    "VALUE",
    "OUTPUT",
    "INPUT A",
    "INPUT B",
    "+ NOISE",
    "+ ISLAND",
    "+ MIX",
    "+ TERRACE",
    "REMOVE LAST",
];

pub fn event(
    e: &mut Editor,
    selected: &mut usize,
    event: Event,
    (x, y): (i32, i32),
) -> Result<bool> {
    let click = matches!(event, Event::Button(Button::Mouse(1), true));
    if matches!(
        event,
        Event::Quit
            | Event::Focus(false)
            | Event::Button(Button::Key(Key::Q | Key::W | Key::S | Key::L), true)
    ) {
        return e.event(event);
    }
    if click && (624..1088).contains(&x) && (12..48).contains(&y) {
        return e.event(Event::Button(
            Button::Key([Key::Q, Key::W, Key::S, Key::L][(x - 624).unsigned_abs() as usize / 116]),
            true,
        ));
    }
    let Some(mut g) = e.world_recipe().cloned() else {
        if click && (840..1080).contains(&x) && (96..136).contains(&y) {
            e.set_world(Some(&Graph::default()))?;
            *selected = 0;
        }
        return Ok(false);
    };
    let last = g.nodes.len() - 1;
    *selected = (*selected).min(last);
    if click && (64..96).contains(&y) && (480..800).contains(&x) {
        if x < 580 {
            *selected = selected.saturating_sub(8);
        } else if x >= 700 {
            *selected = (*selected + 8).min(last);
        }
        return Ok(false);
    }
    if click && (40..240).contains(&x) && (100..580).contains(&y) {
        *selected = *selected / 8 * 8 + (y - 100).unsigned_abs() as usize / 60;
        *selected = (*selected).min(last);
        return Ok(false);
    }
    let (command, plus) = match event {
        Event::Button(Button::Key(Key::Left | Key::Right), true) => (
            1,
            matches!(event, Event::Button(Button::Key(Key::Right), true)),
        ),
        Event::Button(Button::Key(Key::Up), true) => {
            *selected = selected.saturating_sub(1);
            return Ok(false);
        }
        Event::Button(Button::Key(Key::Down), true) => {
            *selected = (*selected + 1).min(last);
            return Ok(false);
        }
        _ if click && (840..1080).contains(&x) && (96..576).contains(&y) && (y - 96) % 48 < 40 => {
            ((y - 96) / 48, x >= 960)
        }
        _ if click && (840..1080).contains(&x) && (580..616).contains(&y) => (10, x >= 960),
        _ => return Ok(false),
    };
    let i = *selected;
    match command {
        0 => {
            g.seed = if plus {
                g.seed.wrapping_add(1)
            } else {
                g.seed.wrapping_sub(1)
            }
        }
        1 => {
            let (_, value, min, max) = parameter(&mut g.nodes[i]);
            *value = if plus {
                value.saturating_add(1).min(max)
            } else {
                value.saturating_sub(1).max(min)
            };
        }
        2 => g.output = i,
        3 | 4 => {
            for _ in 0..i {
                let link = match (&mut g.nodes[i], command) {
                    (Node::Mix { a, .. } | Node::Join { a, .. }, 3) => a,
                    (Node::Mix { b, .. } | Node::Join { b, .. }, 4) => b,
                    (Node::Terrace { input, .. }, 3) => input,
                    _ => return Ok(false),
                };
                *link = (*link + if plus { 1 } else { i - 1 }) % i;
                if g.validate().is_ok() {
                    break;
                }
            }
        }
        5..=8 | 10 => {
            if g.nodes.len() == 64 {
                return Err("64 node limit".into());
            }
            if g.nodes.len() >= 8 || command == 10 {
                g.version = 2;
            }
            g.nodes.push(match command {
                5 => Node::Noise { frequency: 6 },
                6 => Node::Island { radius: 24 },
                7 => Node::Mix {
                    a: g.output,
                    b: i,
                    percent: 50,
                },
                10 => Node::Join {
                    a: g.output,
                    b: i,
                    along_z: plus,
                    blend: 8,
                },
                _ => Node::Terrace { input: i, steps: 8 },
            });
            g.output = last + 1;
        }
        9 => {
            if last == 0 {
                e.set_world(None)?;
                return Ok(false);
            }
            g.nodes.pop();
            g.output = g.output.min(last - 1);
        }
        _ => return Ok(false),
    }
    e.set_world(Some(&g))?;
    if matches!(command, 5..=8 | 10) {
        *selected = g.output;
    }
    Ok(false)
}

pub fn draw(ui: &mut Canvas, font: &Font, e: &Editor, selected: usize, status: &str) {
    let text = |ui: &mut Canvas, s: &str, x, y, color| font.draw(ui, s, x, y, 2, color);
    text(ui, "WORLD GRAPH", 20, 74, MINT);
    text(ui, "LIVE TERRAIN", 260, 74, MUTED);
    text(
        ui,
        &status
            .chars()
            .take(72)
            .collect::<String>()
            .to_ascii_uppercase(),
        20,
        610,
        MUTED,
    );
    let Some(g) = e.world_recipe() else {
        ui.rect(840, 96, 240, 40, ACTIVE);
        text(ui, "CREATE WORLD", 864, 110, MINT);
        return;
    };
    let selected = selected.min(g.nodes.len() - 1);
    let first = selected / 8 * 8;
    for (x, label) in [(480, "PREV"), (700, "NEXT")] {
        ui.rect(x, 64, 100, 32, ACTIVE);
        text(ui, label, x + 12, 72, MINT);
    }
    text(
        ui,
        &format!("{} / {}", first / 8 + 1, g.nodes.len().div_ceil(8)),
        598,
        72,
        WHITE,
    );
    for (x, label) in [(840, "+ JOIN X"), (960, "+ JOIN Z")] {
        ui.rect(x, 580, 116, 36, ACTIVE);
        text(ui, label, x + 8, 590, MINT);
    }
    for (i, &node) in g.nodes.iter().enumerate().skip(first).take(8) {
        let y = 100 + (i - first) as i32 * 60;
        for (port, source) in inputs(node).into_iter().enumerate() {
            if let Some(source) = source {
                let x = 3 + (i - first) as i32 * 5 - port as i32 * 2;
                let from = if source < first {
                    96
                } else {
                    120 + (source - first) as i32 * 60
                };
                let to = y + 14 + port as i32 * 14;
                let color = if i == selected {
                    GOLD
                } else if port == 0 {
                    MUTED
                } else {
                    MINT
                };
                ui.rect(x, from, x.abs_diff(42), 2, color);
                ui.rect(x, from, 2, from.abs_diff(to), color);
                ui.rect(x, to, x.abs_diff(42), 2, color);
            }
        }
        ui.rect(
            42,
            y,
            192,
            46,
            if i == selected {
                ACTIVE
            } else {
                super::Color::rgb(38, 47, 63)
            },
        );
        let label = match node {
            Node::Noise { .. } => "NOISE",
            Node::Island { .. } => "ISLAND",
            Node::Mix { .. } => "MIX",
            Node::Terrace { .. } => "TERRACE",
            Node::Join { along_z, .. } => {
                if along_z {
                    "JOIN Z"
                } else {
                    "JOIN X"
                }
            }
        };
        text(
            ui,
            &format!("{}  {label}", i + 1),
            52,
            y + 15,
            if i == selected { GOLD } else { WHITE },
        );
        if i == g.output {
            text(ui, "OUT", 190, y + 15, MINT);
        }
    }
    let mut node = g.nodes[selected];
    let links = inputs(node);
    let (name, value, _, _) = parameter(&mut node);
    text(ui, &format!("NODE {}  {name}", selected + 1), 840, 74, GOLD);
    for (i, label) in BUTTONS.iter().enumerate() {
        let y = 96 + i as i32 * 48;
        let mut line = label.to_string();
        match i {
            0 => line = format!("SEED {}", g.seed),
            1 => line = format!("VALUE {value}"),
            2 => line = "SET OUTPUT".into(),
            3 | 4 => {
                if let Some(source) = links[i - 3] {
                    line = format!("{label} {}", source + 1);
                } else {
                    continue;
                }
            }
            _ => {}
        }
        ui.rect(840, y, 240, 40, ACTIVE);
        if matches!(i, 0 | 1 | 3 | 4) {
            text(ui, "-", 852, y + 14, MINT);
            text(ui, "+", 1056, y + 14, MINT);
        }
        if line.len() > 14 {
            font.draw(ui, &line, 880, y + 16, 1, WHITE);
        } else {
            text(ui, &line, 880, y + 14, WHITE);
        }
    }
}
