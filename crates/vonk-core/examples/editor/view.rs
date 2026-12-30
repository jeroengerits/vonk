use crate::state::{Editor, Play, ROWS, Result, controls};
#[path = "designer.rs"]
mod designer;
#[path = "nodes.rs"]
mod nodes;
#[path = "properties.rs"]
mod properties;
#[path = "sequence.rs"]
mod sequence;
#[path = "world.rs"]
mod world;
use crate::{assets::Model, state::Action};
use std::{
    cell::RefCell,
    collections::BTreeMap,
    rc::{Rc, Weak},
};
use vonk_core::{
    input::{Button, Key},
    math::{Matrix4, Radians},
    render::{
        Canvas, Color, Gpu3, GpuBatch, GpuMaterial, GpuMesh, GpuVertex, IndexedMesh, Lighting,
        LitVertex, PbrMaterial, PbrView,
    },
    text::{ABEL, FONT, Font, Label, OutlineFont},
    window::{Event, UiEvent},
};

pub const WIDTH: u32 = 1104;
pub const HEIGHT: u32 = 640;
const VIEW_W: u32 = 560;
const VIEW_H: u32 = 480;
const PANEL: Color = Color::rgb(27, 34, 44);
const WHITE: Color = Color::rgb(230, 239, 244);
const MUTED: Color = Color::rgb(151, 173, 191);
const ACTIVE: Color = Color::rgb(42, 72, 84);
const MINT: Color = Color::rgb(115, 236, 205);
const GOLD: Color = Color::rgb(255, 191, 94);

fn cube() -> Result<IndexedMesh> {
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    for axis in 0..3 {
        for side in [-1., 1.] {
            let first = vertices.len() as u32;
            let mut normal = [0.; 3];
            normal[axis] = side;
            for [a, b] in [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]] {
                let mut position = normal;
                position[(axis + 1) % 3] = a;
                position[(axis + 2) % 3] = b;
                vertices.push(LitVertex {
                    vertex: GpuVertex {
                        position: position.map(|c| c * 0.68),
                        color: [1.; 3],
                    },
                    normal,
                    uv: [0.; 2],
                });
            }
            indices.extend([0, 1, 2, 0, 2, 3].map(|i| first + i));
        }
    }
    Ok(IndexedMesh::lit(vertices, indices)?)
}

struct Resident {
    source: Weak<Model>,
    parts: Vec<(GpuMesh, GpuMaterial)>,
}

#[derive(Clone, Copy)]
enum Drag {
    Orbit,
    Pan,
    Axis {
        start: (i32, i32),
        direction: (f32, f32),
    },
}

struct Camera {
    yaw: f32,
    pitch: f32,
    zoom: f32,
    pan: [f32; 2],
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            yaw: -27.,
            pitch: -25.,
            zoom: 1.,
            pan: [0.; 2],
        }
    }
}

impl Camera {
    fn rotation(&self) -> Matrix4 {
        Matrix4::from_angle_x(Radians::from_degrees(self.pitch))
            * Matrix4::from_angle_y(Radians::from_degrees(self.yaw))
    }
    fn matrix(&self) -> Matrix4 {
        let mut projection = Matrix4::IDENTITY;
        projection.rows[0].x = 0.13 * self.zoom;
        projection.rows[1].y = 0.15 * self.zoom;
        projection.rows[0].w = self.pan[0];
        projection.rows[1].w = self.pan[1];
        projection.rows[2].z = 0.012;
        projection.rows[2].w = 0.5;
        projection * self.rotation()
    }
}

pub struct Preview {
    designer: Option<designer::Panel>,
    controls: Option<controls::Panel>,
    pub world: Option<usize>,
    terrain: RefCell<Option<(vonk_core::procedural::Graph, GpuMesh)>>,
    ground: GpuMaterial,
    pub play: Option<Play>,
    pub sequence: Option<sequence::Panel>,
    properties: Option<vonk_core::ui::widgets::Ui>,
    pub graph: Option<nodes::Panel>,
    camera: Camera,
    pointer: (i32, i32),
    drag: Option<Drag>,
    cache: RefCell<BTreeMap<String, Resident>>,
    ids: RefCell<Vec<GpuMaterial>>,
    gpu: Gpu3,
    mesh: GpuMesh,
    regular: GpuMaterial,
    selected: GpuMaterial,
    font: Font,
    brand: Label,
    title: Label,
}

impl Preview {
    pub fn new() -> Result<Self> {
        let outline = OutlineFont::decode(ABEL)?;
        let gpu = Gpu3::new(VIEW_W, VIEW_H)?;
        let mesh = gpu.upload_mesh(&cube()?)?;
        let mut paint = PbrMaterial::default();
        paint.base.factor = [0.22, 0.65, 0.86];
        let regular = gpu.upload_material(&paint)?;
        paint.base.factor = [1., 0.46, 0.09];
        paint.emissive = [0.12, 0.05, 0.01];
        let selected = gpu.upload_material(&paint)?;
        Ok(Self {
            world: None,
            designer: None,
            terrain: RefCell::default(),
            ground: gpu.upload_material(&PbrMaterial::default())?,
            play: None,
            controls: None,
            sequence: None,
            properties: None,
            graph: None,
            camera: Camera::default(),
            pointer: (-1, -1),
            drag: None,
            cache: RefCell::default(),
            ids: RefCell::default(),
            gpu,
            mesh,
            regular,
            selected,
            font: Font::decode(FONT)?,
            brand: outline.layout("VONK", 32)?,
            title: outline.layout("SCENE EDITOR", 24)?,
        })
    }

    fn viewport(&self, e: &Editor, pick: bool) -> Result<Vec<u8>> {
        self.render(e, pick, e.transforms(), &self.camera, true)
    }

    pub fn viewport_pixels(&self, e: &Editor) -> Result<Vec<u8>> {
        self.render(e, false, e.transforms(), &self.camera, false)
    }

    pub fn cinematic(&self, e: &Editor, time: u32) -> Result<Vec<u8>> {
        let empty = Default::default();
        let film = e.timeline().unwrap_or(&empty);
        let models = e.animated_models(film, time)?;
        let camera = sequence::camera(film, time);
        self.render(e, false, &models, &camera, false)
    }

    fn render(
        &self,
        e: &Editor,
        pick: bool,
        models: &[Matrix4],
        camera: &Camera,
        highlight: bool,
    ) -> Result<Vec<u8>> {
        let mut cache = self.cache.borrow_mut();
        cache.retain(|_, asset| asset.source.strong_count() > 0);
        for i in 0..models.len() {
            let Some(name) = e.mesh(i) else { continue };
            let source = &e.assets.models[name];
            if cache
                .get(name)
                .is_some_and(|s| s.source.ptr_eq(&Rc::downgrade(source)))
            {
                continue;
            }
            let mut parts = Vec::new();
            for part in source.iter() {
                parts.push((
                    self.gpu.upload_mesh(&part.mesh)?,
                    self.gpu.upload_material(&part.material)?,
                ));
            }
            cache.insert(
                name.into(),
                Resident {
                    source: Rc::downgrade(source),
                    parts,
                },
            );
        }
        let mut ids = self.ids.borrow_mut();
        if pick {
            while ids.len() < models.len() {
                let id = ids.len() + 1;
                let material = PbrMaterial {
                    emissive: [(id % 256) as f32 / 255., (id / 256) as f32 / 255., 0.],
                    ..Default::default()
                };
                ids.push(self.gpu.upload_material(&material)?);
            }
        }
        let mut terrain = self.terrain.borrow_mut();
        match e.world_recipe() {
            Some(recipe) if terrain.as_ref().is_none_or(|(old, _)| old != recipe) => {
                *terrain = Some((recipe.clone(), self.gpu.upload_mesh(&world::mesh(recipe)?)?));
            }
            None => *terrain = None,
            _ => {}
        }
        let mut batches = Vec::new();
        for (i, model) in models.iter().enumerate() {
            let transforms = std::slice::from_ref(model);
            if i == 0
                && let Some((_, mesh)) = terrain.as_ref()
            {
                batches.push(GpuBatch {
                    mesh,
                    material: if pick { &ids[0] } else { &self.ground },
                    transforms,
                });
                if e.mesh(i).is_none() {
                    continue;
                }
            }
            if let Some(name) = e.mesh(i) {
                for (mesh, material) in &cache[name].parts {
                    batches.push(GpuBatch {
                        mesh,
                        material: if pick { &ids[i] } else { material },
                        transforms,
                    });
                }
            } else {
                batches.push(GpuBatch {
                    mesh: &self.mesh,
                    material: if pick {
                        &ids[i]
                    } else if highlight && i == e.selected {
                        &self.selected
                    } else {
                        &self.regular
                    },
                    transforms,
                });
            }
        }
        let forward = camera.rotation().rows[2];
        Ok(self.gpu.render_scene(
            &batches,
            PbrView {
                transform: camera.matrix(),
                eye: [-20. * forward.x, -20. * forward.y, -20. * forward.z],
                light: Lighting {
                    ambient: [if pick { 0. } else { 0.24 }; 3],
                    directional: [if pick { 0. } else { 3. }; 3],
                    to_light: [-0.45, 0.8, -0.65],
                },
                shadow: None,
            },
        )?)
    }

    pub fn center(&self, e: &Editor, i: usize) -> (i32, i32) {
        let m = self.camera.matrix() * e.transforms()[i];
        (
            (536. + 280. * m.rows[0].w).round().clamp(-10000., 10000.) as i32,
            (340. - 240. * m.rows[1].w).round().clamp(-10000., 10000.) as i32,
        )
    }

    pub fn handles(&self, e: &Editor) -> [(i32, i32); 3] {
        let (x, y) = self.center(e, e.selected);
        let m = (self.camera.matrix() * e.parent_model()).transpose();
        std::array::from_fn(|i| {
            let v = m.rows[i];
            let (dx, dy) = (280. * v.x, -240. * v.y);
            let length = dx.hypot(dy).max(0.0001);
            (
                x + (dx * 58. / length).round() as i32,
                y + (dy * 58. / length).round() as i32,
            )
        })
    }

    pub fn dragging(&self) -> bool {
        self.designer.is_some()
            || self.controls.is_some()
            || self.properties.is_some()
            || self.drag.is_some()
            || self.graph.as_ref().is_some_and(|p| p.dragging())
    }

    pub fn open_properties(&mut self, e: &Editor) -> Result<()> {
        self.properties = Some(properties::open(e)?);
        self.drag = None;
        Ok(())
    }

    pub fn open_designer(&mut self) {
        self.drag = None;
        self.designer = Some(Default::default());
    }

    pub fn ui_event(&mut self, e: &mut Editor, event: &UiEvent) -> Result<bool> {
        if let UiEvent::Platform(event) = event {
            return self.event(e, *event);
        }
        if let Some(panel) = &mut self.graph
            && panel.edit_literal(e, event)?
        {
            return Ok(false);
        }
        if let Some(panel) = &mut self.designer {
            panel.text(e, event);
            return Ok(false);
        }
        if let Some(game) = &mut self.play {
            game.ui_input(event);
            return Ok(false);
        }
        if self.controls.is_some() || self.world.is_some() {
            return Ok(false);
        }
        if let Some(panel) = &mut self.properties {
            if properties::event(panel, e, event, self.pointer)? {
                self.properties = None;
            }
        } else if matches!(event, UiEvent::Tab(_))
            && self.graph.is_none()
            && self.sequence.is_none()
        {
            self.open_properties(e)?;
        }
        Ok(false)
    }

    pub fn advance_play(&mut self, e: &Editor, elapsed: u32) -> Result<bool> {
        match &mut self.play {
            Some(game) => game.advance(e, elapsed),
            None => Ok(false),
        }
    }

    pub fn event(&mut self, e: &mut Editor, event: Event) -> Result<bool> {
        let (x, y) = self.pointer;
        if let Event::Pointer(px, py) = event {
            self.pointer = (px, py);
        }
        if let Some(panel) = &mut self.graph
            && panel.edit_literal(e, &UiEvent::Platform(event))?
        {
            return Ok(false);
        }
        let click = matches!(event, Event::Button(Button::Mouse(1), true));
        if let Some(panel) = &mut self.designer {
            if matches!(event, Event::Quit) {
                return e.event(event);
            }
            if matches!(event, Event::Focus(false)) {
                self.pointer = (-1, -1);
            }
            if panel.event(e, event, self.pointer)? {
                self.designer = None;
                self.pointer = (-1, -1);
            }
            return Ok(false);
        }
        if click
            && self.controls.is_none()
            && self.world.is_none()
            && self.play.is_none()
            && self.properties.is_none()
            && self.sequence.is_none()
            && self.graph.is_none()
            && (566..646).contains(&x)
            && (600..636).contains(&y)
        {
            self.open_designer();
            e.event(Event::Focus(false))?;
            return Ok(false);
        }
        if let Some(panel) = &mut self.controls {
            if matches!(event, Event::Quit) {
                return e.event(event);
            }
            if matches!(event, Event::Focus(false)) {
                self.pointer = (-1, -1);
            }
            if panel.event(e, event, (x, y))? {
                if click && let Some(game) = &mut self.play {
                    game.apply_controls(panel.profile.clone());
                }
                self.controls = None;
                self.pointer = (-1, -1);
            }
            return Ok(false);
        }
        if click
            && self.world.is_none()
            && self.graph.is_none()
            && self.sequence.is_none()
            && self.properties.is_none()
            && ((self.play.is_none() && (394..554).contains(&x) && (600..636).contains(&y))
                || (self.play.is_some() && (844..1050).contains(&x) && (410..454).contains(&y)))
        {
            self.controls = Some(controls::Panel::open(e)?);
            self.drag = None;
            if let Some(game) = &mut self.play {
                game.pause(true);
            }
            e.event(Event::Focus(false))?;
            return Ok(false);
        }
        if let Some(selected) = &mut self.world {
            if matches!(event, Event::Button(Button::Key(Key::Escape), true))
                || (click && (430..610).contains(&x) && (12..48).contains(&y))
            {
                self.world = None;
                return Ok(false);
            }
            return world::event(e, selected, event, (x, y));
        }
        if self.graph.is_none()
            && self.sequence.is_none()
            && self.properties.is_none()
            && click
            && (250..380).contains(&x)
            && (600..636).contains(&y)
        {
            self.drag = None;
            self.world = Some(0);
            return Ok(false);
        }
        if let Some(game) = &mut self.play {
            let toolbar = click && (12..48).contains(&y);
            if matches!(
                event,
                Event::Button(Button::Key(Key::Escape), true) | Event::Quit
            ) || (toolbar && (920..1088).contains(&x))
            {
                self.play = None;
                self.pointer = (-1, -1);
                if matches!(event, Event::Quit) {
                    return e.event(event);
                }
            } else if game.typing() && matches!(event, Event::Button(Button::Key(_), _)) {
                game.input(event);
            } else if matches!(event, Event::Button(Button::Key(Key::P), true))
                || (toolbar && (560..728).contains(&x))
            {
                game.pause(!game.paused);
            } else if matches!(event, Event::Button(Button::Key(Key::Enter), true))
                || (toolbar && (740..908).contains(&x))
            {
                game.step(e)?;
            } else {
                if matches!(event, Event::Focus(false)) {
                    self.pointer = (-1, -1);
                }
                game.input(event);
            }
            return Ok(false);
        }
        if let Some(panel) = &mut self.sequence {
            if matches!(event, Event::Button(Button::Key(Key::Escape), true))
                || (matches!(event, Event::Button(Button::Mouse(1), true))
                    && (430..610).contains(&x)
                    && (12..48).contains(&y))
            {
                self.sequence = None;
                return Ok(false);
            }
            return panel.event(e, event, self.pointer);
        }
        if self.graph.is_none()
            && self.properties.is_none()
            && matches!(event, Event::Button(Button::Mouse(1), true))
            && (16..234).contains(&x)
            && (600..636).contains(&y)
        {
            self.drag = None;
            if x >= 150 {
                self.play = Some(Play::start(e)?);
                e.event(Event::Focus(false))?;
            } else {
                self.sequence = Some(Default::default());
            }
            return Ok(false);
        }
        if let Some(panel) = &mut self.properties {
            if matches!(event, Event::Quit) {
                return Err("Apply or cancel properties before closing".into());
            }
            if matches!(event, Event::Focus(false)) {
                self.pointer = (-1, -1);
                e.event(event)?;
            }
            if properties::event(panel, e, &UiEvent::Platform(event), self.pointer)? {
                self.properties = None;
            }
            return Ok(false);
        }
        if self.graph.is_none()
            && matches!(event, Event::Button(Button::Mouse(1), true))
            && (836..1092).contains(&x)
            && (98..135).contains(&y)
        {
            self.open_properties(e)?;
            return Ok(false);
        }
        if matches!(event, Event::Button(Button::Mouse(1), true))
            && (430..610).contains(&x)
            && (12..48).contains(&y)
        {
            self.drag = None;
            self.graph = if self.graph.is_some() {
                None
            } else {
                Some(nodes::Panel::default())
            };
            return Ok(false);
        }
        if let Some(panel) = &mut self.graph {
            return panel.event(e, event, (x, y));
        }
        let inside = (256..816).contains(&x) && (100..580).contains(&y);
        match event {
            Event::Pointer(px, py) => {
                self.pointer = (px, py);
                if px < 0 || py < 0 {
                    self.drag = None;
                }
                match self.drag {
                    Some(Drag::Orbit) => {
                        self.camera.yaw += (px - x) as f32 * 0.5;
                        self.camera.pitch =
                            (self.camera.pitch + (py - y) as f32 * 0.5).clamp(-89., 89.);
                    }
                    Some(Drag::Pan) => {
                        self.camera.pan[0] += (px - x) as f32 / 280.;
                        self.camera.pan[1] -= (py - y) as f32 / 240.;
                    }
                    _ => {}
                }
            }
            Event::Focus(false) => self.drag = None,
            Event::Button(Button::Mouse(1), false) => {
                if let Some(Drag::Axis { start, direction }) = self.drag.take() {
                    let distance =
                        (x - start.0) as f32 * direction.0 + (y - start.1) as f32 * direction.1;
                    let steps = (distance / 24.).round() as i32;
                    if steps != 0 {
                        e.apply(Action::Adjust(steps))?;
                    }
                }
                return Ok(false);
            }
            Event::Button(Button::Mouse(2 | 3), false) => {
                self.drag = None;
                return Ok(false);
            }
            Event::Button(Button::Mouse(button), true) if inside => {
                self.drag = match button {
                    2 => Some(Drag::Pan),
                    3 => Some(Drag::Orbit),
                    1 => {
                        let (cx, cy) = self.center(e, e.selected);
                        for (axis, (hx, hy)) in self.handles(e).into_iter().enumerate() {
                            if x.abs_diff(hx) <= 10 && y.abs_diff(hy) <= 10 {
                                e.apply(Action::Field(e.field / 3 * 3 + axis))?;
                                self.drag = Some(Drag::Axis {
                                    start: (x, y),
                                    direction: ((hx - cx) as f32 / 58., (hy - cy) as f32 / 58.),
                                });
                                return Ok(false);
                            }
                        }
                        let pixels = self.viewport(e, true)?;
                        let i = 4 * (usize::try_from(y - 100)? * 560 + usize::try_from(x - 256)?);
                        let id = usize::from(pixels[i]) + usize::from(pixels[i + 1]) * 256;
                        if id != 0 {
                            e.apply(Action::Select(id - 1))?;
                        }
                        None
                    }
                    _ => None,
                };
                return Ok(false);
            }
            Event::Button(Button::Key(key), true) => {
                self.drag = None;
                match key {
                    Key::R => self.camera.yaw += 15.,
                    Key::M => self.camera.zoom = (self.camera.zoom * 1.25).min(16.),
                    Key::P => self.camera.zoom = (self.camera.zoom / 1.25).max(0.0625),
                    Key::Enter => self.camera = Camera::default(),
                    _ => return e.event(event),
                }
                return Ok(false);
            }
            _ => {}
        }
        e.event(event)
    }

    pub fn frame(&self, e: &Editor, status: &str) -> Result<Vec<u8>> {
        let mut ui = Canvas::new(WIDTH, HEIGHT)?;
        ui.clear(Color::rgb(15, 20, 28));
        ui.rect(0, 0, WIDTH, 60, PANEL);
        ui.rect(0, 64, 248, 528, PANEL);
        ui.rect(824, 64, 280, 528, PANEL);
        let text = |ui: &mut Canvas, s: &str, x, y, color| self.font.draw(ui, s, x, y, 2, color);
        self.brand.draw(&mut ui, 20, 14, MINT);
        if let Some(panel) = &self.designer {
            panel.draw(e, &mut ui, &self.font, status)?;
            return Ok(ui.pixels().to_vec());
        }
        if let Some(panel) = &self.controls {
            text(&mut ui, "PLAY CONTROLS    ESC CANCEL", 300, 22, MINT);
            text(&mut ui, "PRIMARY", 316, 62, MUTED);
            text(&mut ui, "ALTERNATE", 592, 62, MUTED);
            for (i, name) in controls::NAMES.iter().enumerate() {
                let y = 96 + i as i32 * 60;
                text(&mut ui, name, 186, y + 16, MINT);
                for (slot, x) in [(i, 300), (i + 6, 576)] {
                    ui.rect(x, y, 264, 48, ACTIVE);
                    let color = if panel.capture == Some(slot) {
                        GOLD
                    } else {
                        WHITE
                    };
                    text(&mut ui, &panel.profile.label(slot), x + 16, y + 16, color);
                }
                if panel.profile.alternate[i].is_some() {
                    ui.rect(852, y, 108, 48, ACTIVE);
                    text(&mut ui, "CLEAR", 868, y + 16, MINT);
                }
            }
            text(&mut ui, &panel.message, 270, 476, GOLD);
            for (x, name) in [(300, "SAVE"), (572, "DEFAULTS")] {
                ui.rect(x, 520, 232, 48, ACTIVE);
                text(&mut ui, name, x + 22, 536, MINT);
            }
            text(
                &mut ui,
                &status
                    .chars()
                    .take(78)
                    .collect::<String>()
                    .to_ascii_uppercase(),
                20,
                610,
                MUTED,
            );
            return Ok(ui.pixels().to_vec());
        }
        if let Some(game) = &self.play {
            text(
                &mut ui,
                if game.paused { "PAUSED" } else { "PLAYING" },
                100,
                23,
                GOLD,
            );
            text(&mut ui, &format!("TICK {}", game.ticks), 260, 23, WHITE);
            for (x, label) in [
                (560, if game.paused { "P RESUME" } else { "P PAUSE" }),
                (740, "ENTER STEP"),
                (920, "ESC STOP"),
            ] {
                ui.rect(x, 12, 168, 36, ACTIVE);
                text(&mut ui, label, x + 12, 23, MINT);
            }
            text(&mut ui, "CONTROLLED NODE", 20, 94, MUTED);
            text(
                &mut ui,
                &e.rows()[e.selected]
                    .1
                    .chars()
                    .take(17)
                    .collect::<String>()
                    .to_ascii_uppercase(),
                20,
                132,
                WHITE,
            );
            for (i, (axis, n)) in ["X", "Y", "Z"].into_iter().zip(game.position()).enumerate() {
                text(
                    &mut ui,
                    &format!("{axis}  {n}"),
                    20,
                    190 + i as i32 * 36,
                    GOLD,
                );
            }
            text(&mut ui, "GAME INPUT", 844, 94, MINT);
            for i in 0..6 {
                text(
                    &mut ui,
                    &game.profile.row(i),
                    836,
                    128 + i as i32 * 46,
                    WHITE,
                );
                if game.profile.alternate[i].is_some() {
                    text(
                        &mut ui,
                        &game.profile.label(i + 6),
                        850,
                        149 + i as i32 * 46,
                        MUTED,
                    );
                }
            }
            ui.rect(844, 410, 206, 44, ACTIVE);
            text(&mut ui, "CONTROLS", 862, 424, MINT);
            text(
                &mut ui,
                &status
                    .chars()
                    .take(82)
                    .collect::<String>()
                    .to_ascii_uppercase(),
                20,
                610,
                MUTED,
            );
            let frame = self.render(e, false, game.models(), &self.camera, false)?;
            if !game.widgets.is_empty() {
                use vonk_core::render::{Rect, Sprite, Texture};
                let texture = Texture::new(VIEW_W, VIEW_H, frame).ok_or("invalid play frame")?;
                let sprite = Sprite::new(&texture, Rect::new(0, 0, VIEW_W, VIEW_H))
                    .ok_or("invalid play viewport")?;
                ui.blit(sprite, Rect::new(256, 100, VIEW_W, VIEW_H));
                for (i, widget) in game.widgets.iter().enumerate() {
                    let [x, y, _, _] = game.layout.bounds(i);
                    properties::paint(widget, &mut ui, &self.font, 256 + x, 100 + y);
                }
                return Ok(ui.pixels().to_vec());
            }
            let mut rgb = ui.pixels().to_vec();
            for (i, pixel) in frame.as_chunks::<4>().0.iter().enumerate() {
                let dst =
                    3 * ((i / VIEW_W as usize + 100) * WIDTH as usize + 256 + i % VIEW_W as usize);
                rgb[dst..dst + 3].copy_from_slice(&pixel[..3]);
            }
            return Ok(rgb);
        }
        self.title.draw(&mut ui, 100, 18, WHITE);
        text(
            &mut ui,
            if e.dirty() { "UNSAVED" } else { "READY" },
            300,
            23,
            GOLD,
        );
        for (i, s) in ["Q UNDO", "W REDO", "S SAVE", "L LOAD"]
            .into_iter()
            .enumerate()
        {
            let x = 624 + i as i32 * 116;
            ui.rect(x, 12, 110, 36, ACTIVE);
            text(&mut ui, s, x + 16, 23, WHITE);
        }
        ui.rect(430, 12, 180, 36, ACTIVE);
        text(
            &mut ui,
            if self.graph.is_some() || self.sequence.is_some() || self.world.is_some() {
                "BACK TO SCENE"
            } else {
                "EDIT GRAPH"
            },
            446,
            23,
            MINT,
        );
        if let Some(selected) = self.world {
            world::draw(&mut ui, &self.font, e, selected, status);
            let mut rgb = ui.pixels().to_vec();
            let pixels = self.viewport_pixels(e)?;
            for (i, p) in pixels.as_chunks::<4>().0.iter().enumerate() {
                let dst = 3 * ((i / 560 + 100) * WIDTH as usize + i % 560 + 256);
                if p[..3] != [0; 3] {
                    rgb[dst..dst + 3].copy_from_slice(&p[..3]);
                }
            }
            return Ok(rgb);
        }
        if let Some(panel) = &self.graph {
            panel.draw(&mut ui, &self.font, e, status);
            return Ok(ui.pixels().to_vec());
        }
        if let Some(panel) = &self.sequence {
            panel.draw(&mut ui, &self.font, e, status)?;
            let mut rgb = ui.pixels().to_vec();
            let frame = self.cinematic(e, panel.player.time())?;
            for (i, p) in frame.as_chunks::<4>().0.iter().enumerate() {
                let dst = 3 * ((i / 560 + 68) * WIDTH as usize + i % 560 + 256);
                rgb[dst..dst + 3].copy_from_slice(&p[..3]);
            }
            return Ok(rgb);
        }
        let rows = e.rows();
        text(&mut ui, "HIERARCHY", 20, 75, MUTED);
        for (i, &(depth, name)) in rows.iter().enumerate().skip(e.first()).take(ROWS) {
            let y = 100 + 32 * (i - e.first()) as i32;
            let indent = depth.min(6);
            if e.selected == i {
                ui.rect(12, y, 224, 30, ACTIVE);
                ui.rect(12, y, 4, 30, GOLD);
            }
            let label: String = name
                .chars()
                .take(16 - indent)
                .map(|c| {
                    if c.is_ascii_graphic() {
                        c.to_ascii_uppercase()
                    } else {
                        ' '
                    }
                })
                .collect();
            text(
                &mut ui,
                &label,
                24 + 12 * indent as i32,
                y + 8,
                if e.selected == i { GOLD } else { WHITE },
            );
        }
        text(
            &mut ui,
            &format!(
                "{} NODE{}",
                rows.len(),
                if rows.len() == 1 { "" } else { "S" }
            ),
            20,
            328,
            MUTED,
        );
        text(&mut ui, "ASSETS", 20, 365, MINT);
        text(&mut ui, "<  >", 172, 365, WHITE);
        for (row, name) in e.assets.names.iter().skip(e.page * 5).take(5).enumerate() {
            let y = 396 + row as i32 * 32;
            let active = e.mesh(e.selected).unwrap_or("Box") == name;
            if active {
                ui.rect(12, y, 224, 29, ACTIVE);
            }
            let label = name
                .chars()
                .take(17)
                .collect::<String>()
                .to_ascii_uppercase();
            text(
                &mut ui,
                &label,
                22,
                y + 8,
                if active { MINT } else { WHITE },
            );
        }
        text(&mut ui, "CLICK TO ASSIGN", 20, 564, MUTED);
        text(&mut ui, "R ORBIT  M P ZOOM  ENTER RESET", 264, 75, MUTED);
        text(
            &mut ui,
            ["MOVE", "TURN", "SIZE"][e.field / 3],
            746,
            75,
            GOLD,
        );
        text(&mut ui, "INSPECTOR", 844, 75, MUTED);
        let components = e.inspect()?;
        let title = rows[e.selected]
            .1
            .chars()
            .take(19)
            .map(|c| {
                if c.is_ascii_graphic() {
                    c.to_ascii_uppercase()
                } else {
                    ' '
                }
            })
            .collect::<String>();
        ui.rect(836, 98, 256, 36, ACTIVE);
        text(
            &mut ui,
            &title.chars().take(15).collect::<String>(),
            844,
            108,
            GOLD,
        );
        text(&mut ui, "TAB", 1044, 108, MINT);
        text(
            &mut ui,
            &format!(
                "{} COMPONENT{}",
                components.len(),
                if components.len() == 1 { "" } else { "S" }
            ),
            844,
            140,
            MUTED,
        );
        for (i, value) in e.fields()?.iter().enumerate() {
            let y = 184 + 36 * i as i32;
            let group = ["position", "rotation", "scale"][i / 3];
            if e.field == i {
                ui.rect(836, y, 256, 32, ACTIVE);
            }
            let label = ["MOVE", "DEG", "SIZE %"][i / 3];
            text(
                &mut ui,
                &format!("{label} {}", ["X", "Y", "Z"][i % 3]),
                844,
                y + 9,
                if e.field == i { MINT } else { WHITE },
            );
            text(
                &mut ui,
                &format!("{value:>11}"),
                956,
                y + 9,
                if components.contains_key(group) {
                    WHITE
                } else {
                    MUTED
                },
            );
        }
        for (x, label) in [(836, "DECREASE"), (964, "INCREASE")] {
            ui.rect(x, 524, 124, 40, ACTIVE);
            text(&mut ui, label, x + 14, 538, MINT);
        }
        ui.rect(16, 600, 128, 36, ACTIVE);
        text(&mut ui, "TIMELINE", 32, 610, MINT);
        ui.rect(150, 600, 84, 36, ACTIVE);
        text(&mut ui, "PLAY", 166, 610, GOLD);
        ui.rect(250, 600, 130, 36, ACTIVE);
        text(&mut ui, "WORLD", 274, 610, MINT);
        ui.rect(394, 600, 160, 36, ACTIVE);
        text(&mut ui, "CONTROLS", 410, 610, MINT);
        ui.rect(566, 600, 80, 36, ACTIVE);
        text(&mut ui, "UI", 590, 610, MINT);
        text(
            &mut ui,
            &status
                .chars()
                .take(36)
                .collect::<String>()
                .to_ascii_uppercase(),
            660,
            610,
            MINT,
        );
        if let Some(panel) = &self.properties {
            properties::draw(panel, &mut ui, &self.font);
            return Ok(ui.pixels().to_vec());
        }
        let mut rgb = ui.pixels().to_vec();
        let viewport = self.viewport(e, false)?;
        for (i, pixel) in viewport.as_chunks::<4>().0.iter().enumerate() {
            let (x, y) = (i % VIEW_W as usize, i / VIEW_W as usize);
            let dst = 3 * ((y + 100) * WIDTH as usize + x + 256);
            let background = if x.is_multiple_of(40) || y.is_multiple_of(40) {
                [32, 43, 55]
            } else {
                [19, 26, 36]
            };
            rgb[dst..dst + 3].copy_from_slice(if pixel[..3] == [0; 3] {
                &background
            } else {
                &pixel[..3]
            });
        }
        let (cx, cy) = self.center(e, e.selected);
        let mut dot = |x: i32, y: i32, r: i32, color: [u8; 3]| {
            for py in (y - r)..=(y + r) {
                for px in (x - r)..=(x + r) {
                    if (256..816).contains(&px) && (100..580).contains(&py) {
                        let i = 3
                            * (py.unsigned_abs() as usize * WIDTH as usize
                                + px.unsigned_abs() as usize);
                        rgb[i..i + 3].copy_from_slice(&color);
                    }
                }
            }
        };
        for (axis, (x, y)) in self.handles(e).into_iter().enumerate() {
            let color = [[255, 106, 96], [107, 234, 155], [99, 167, 255]][axis];
            for i in 0..=60 {
                dot(cx + (x - cx) * i / 60, cy + (y - cy) * i / 60, 1, color);
            }
            if axis == e.field % 3 {
                dot(x, y, 7, [255; 3]);
            }
            dot(x, y, 5, color);
        }
        dot(cx, cy, 3, [255, 200, 90]);
        if let Some(Drag::Axis { .. }) = self.drag {
            dot(self.pointer.0, self.pointer.1, 5, [255; 3]);
        }
        Ok(rgb)
    }
}
