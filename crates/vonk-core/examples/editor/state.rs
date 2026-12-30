use crate::assets::Assets;
#[path = "controls.rs"]
pub mod controls;
#[path = "layout.rs"]
pub mod layout;
#[path = "play.rs"]
mod play;
pub use play::Play;
use std::{
    collections::{BTreeMap, VecDeque},
    io,
    path::{Path, PathBuf},
    time::Duration,
};
use vonk_core::{
    ecs::{Entity, World},
    hierarchy::children,
    input::{Button, Key},
    math::{Matrix4, Radians},
    prefab::{Registry, SceneDocument, Value},
    script::{Graph, dispatch},
    storage,
    timeline::{Channel, Timeline},
    window::Event,
};

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const LIMIT: u64 = 8 * 1024 * 1024;
const COMPONENTS: [&str; 3] = ["position", "rotation", "scale"];
pub const ROWS: usize = 7;

#[derive(Clone, Copy, PartialEq)]
pub enum Action {
    Select(usize),
    Field(usize),
    Adjust(i32),
    Assign(usize),
    Browse(i32),
    Undo,
    Redo,
    Save,
    Load,
    Quit,
}

struct Change {
    node: usize,
    field: usize,
    before: BTreeMap<String, Value>,
    after: BTreeMap<String, Value>,
}

struct Scene {
    document: SceneDocument,
    world: World,
    entities: Vec<Entity>,
    models: Vec<Matrix4>,
}

fn local_matrix(position: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) -> Matrix4 {
    let mut size = Matrix4::IDENTITY;
    size.rows[0].x = scale[0] / 100.;
    size.rows[1].y = scale[1] / 100.;
    size.rows[2].z = scale[2] / 100.;
    let [x, y, z] = rotation.map(Radians::from_degrees);
    let mut local =
        Matrix4::from_angle_z(z) * Matrix4::from_angle_y(y) * Matrix4::from_angle_x(x) * size;
    for (row, value) in local.rows.iter_mut().zip(position) {
        row.w = value;
    }
    local
}

impl Scene {
    fn build(registry: &Registry, document: SceneDocument) -> Result<Self> {
        if document.nodes.len() > 512 {
            return Err("preview limit is 512 nodes".into());
        }
        let mut world = World::default();
        let root = registry.compile(&document)?.spawn(&mut world)?;
        let mut stack = vec![root];
        let mut entities = Vec::new();
        let mut models = Vec::new();
        let mut ancestors = Vec::new();
        while let Some(entity) = stack.pop() {
            if let Some(ui) = world.get::<layout::Layout>(entity) {
                if entity != root {
                    return Err("UI must be on the scene root".into());
                }
                ui.validate()?;
            }
            if let Some(recipe) = world.get::<vonk_core::procedural::Graph>(entity) {
                if entity != root {
                    return Err("world graph must be on the root".into());
                }
                recipe.validate()?;
            }
            if let Some(graph) = world.get::<Graph>(entity) {
                graph.validate()?;
            }
            let depth = document.nodes[entities.len()].depth;
            if let Some(film) = world.get::<Timeline>(entity) {
                film.validate()?;
                if depth != 0
                    || film.tracks.iter().any(|t| {
                        binding(t.channel).is_some_and(|(node, _)| node >= document.nodes.len())
                    })
                {
                    return Err("timeline must be on root and reference existing nodes".into());
                }
            }
            ancestors.truncate(depth);
            let parent = ancestors.last().copied().unwrap_or(Matrix4::IDENTITY);
            let pos = world.get::<[i32; 3]>(entity).copied().unwrap_or_default();
            let rotation = world.get::<[i16; 3]>(entity).copied().unwrap_or_default();
            let scale = world.get::<[u16; 3]>(entity).copied().unwrap_or([100; 3]);
            if scale.contains(&0) {
                return Err("scale must be positive".into());
            }
            let local = local_matrix(
                pos.map(|x| x as f32),
                rotation.map(f32::from),
                scale.map(f32::from),
            );
            let model = parent * local;
            if model.try_inverse().is_none() {
                return Err("invalid world transform".into());
            }
            models.push(model);
            ancestors.push(model);
            entities.push(entity);
            let mut next = children(&world, entity).collect::<Vec<_>>();
            next.reverse();
            stack.extend(next);
        }
        if registry.capture(&world, root)? != document {
            return Err("scene round trip failed".into());
        }
        Ok(Self {
            document,
            world,
            entities,
            models,
        })
    }
}

pub struct Watch {
    files: vonk_core::asset::FileWatch,
    pending: Vec<PathBuf>,
}

impl Default for Watch {
    fn default() -> Self {
        Self {
            files: vonk_core::asset::FileWatch::new(Duration::from_millis(150), 64 * 1024 * 1024),
            pending: Vec::new(),
        }
    }
}

fn dependencies(path: &Path, doc: &SceneDocument) -> Vec<PathBuf> {
    let base = path.with_file_name("assets");
    doc.nodes
        .iter()
        .filter_map(|node| {
            let name = node.components.get("mesh")?.as_str()?;
            (!name.starts_with('@') && Path::new(name).file_name()?.to_str()? == name)
                .then(|| base.join(name))
        })
        .collect()
}

impl Watch {
    pub fn poll(
        &mut self,
        e: &mut Editor,
        now: Duration,
        validate: impl FnOnce(&Editor) -> Result<()>,
    ) -> Result<bool> {
        let active = dependencies(&e.path, &e.scene.document);
        let paths = std::iter::once(e.path.as_path())
            .chain(active.iter().chain(&self.pending).map(PathBuf::as_path));
        if !self.files.poll(now, paths) {
            return Ok(false);
        }
        let disk = storage::read(&e.path, LIMIT)?;
        let replace = disk != e.disk;
        if replace && e.dirty() {
            return Err("scene changed on disk; reload to discard edits".into());
        }
        self.pending.clear();
        let doc = if replace {
            let doc = SceneDocument::decode(disk.as_deref().ok_or("scene deleted")?)?;
            self.pending = dependencies(&e.path, &doc);
            doc
        } else {
            e.scene.document.clone()
        };
        let mut candidate = Editor::from_document(&e.path, disk, doc)?;
        candidate.pointer = e.pointer;
        validate(&candidate)?;
        if replace {
            *e = candidate;
        } else {
            e.assets = candidate.assets;
            e.page = e.page.min((e.assets.names.len() - 1) / 5);
        }
        self.pending.clear();
        Ok(true)
    }
}

pub struct Editor {
    pub assets: Assets,
    pub page: usize,
    registry: Registry,
    scene: Scene,
    path: PathBuf,
    disk: Option<Vec<u8>>,
    saved: SceneDocument,
    undo: VecDeque<Change>,
    redo: Vec<Change>,
    pointer: (i32, i32),
    confirm: Option<Action>,
    pub selected: usize,
    pub field: usize,
}

impl Editor {
    pub fn open(path: &Path) -> Result<Self> {
        let disk = storage::read(path, LIMIT)?;
        let saved =
            SceneDocument::decode(disk.as_deref().unwrap_or(include_bytes!("../village.json")))?;
        Self::from_document(path, disk, saved)
    }

    fn from_document(path: &Path, disk: Option<Vec<u8>>, saved: SceneDocument) -> Result<Self> {
        let mut registry = Registry::default();
        registry.register::<String>("name")?;
        registry.register::<Graph>("script")?;
        registry.register::<vonk_core::procedural::Graph>("world")?;
        registry.register::<Timeline>("timeline")?;
        registry.register::<layout::Layout>("ui")?;
        registry.register::<Box<str>>("mesh")?;
        registry.register::<[i32; 3]>("position")?;
        registry.register::<[i16; 3]>("rotation")?;
        registry.register::<[u16; 3]>("scale")?;
        let scene = Scene::build(&registry, saved.clone())?;
        let mut assets = Assets::scan(path)?;
        assets.resolve(&saved)?;
        Ok(Self {
            assets,
            page: 0,
            registry,
            scene,
            path: path.into(),
            disk,
            saved,
            undo: VecDeque::new(),
            redo: Vec::new(),
            pointer: (-1, -1),
            confirm: None,
            selected: 0,
            field: 0,
        })
    }

    pub fn dirty(&self) -> bool {
        self.saved != self.scene.document
    }
    pub fn rows(&self) -> Vec<(usize, &str)> {
        self.scene
            .document
            .nodes
            .iter()
            .map(|n| {
                (
                    n.depth,
                    n.components
                        .get("name")
                        .and_then(Value::as_str)
                        .unwrap_or("Unnamed"),
                )
            })
            .collect()
    }
    pub fn inspect(&self) -> Result<BTreeMap<String, Value>> {
        Ok(self
            .registry
            .inspect(&self.scene.world, self.scene.entities[self.selected])?)
    }
    pub fn transforms(&self) -> &[Matrix4] {
        &self.scene.models
    }
    pub fn first(&self) -> usize {
        self.selected.saturating_sub(ROWS - 1)
    }

    pub fn fields(&self) -> Result<[i64; 9]> {
        self.local_fields(self.selected)
    }

    pub fn local_fields(&self, node: usize) -> Result<[i64; 9]> {
        let values = &self
            .scene
            .document
            .nodes
            .get(node)
            .ok_or("missing entity")?
            .components;
        Ok(std::array::from_fn(|i| {
            values
                .get(COMPONENTS[i / 3])
                .and_then(|v| v[i % 3].as_i64())
                .unwrap_or(if i >= 6 { 100 } else { 0 })
        }))
    }

    pub fn mesh(&self, node: usize) -> Option<&str> {
        self.scene.document.nodes[node]
            .components
            .get("mesh")
            .and_then(Value::as_str)
    }

    pub fn parent_model(&self) -> Matrix4 {
        let depth = self.scene.document.nodes[self.selected].depth;
        self.scene.document.nodes[..self.selected]
            .iter()
            .rposition(|n| n.depth < depth)
            .map_or(Matrix4::IDENTITY, |i| self.scene.models[i])
    }

    pub fn graph(&self) -> Option<&Graph> {
        self.scene
            .world
            .get::<Graph>(self.scene.entities[self.selected])
    }

    pub fn root_events(&self) -> impl Iterator<Item = &str> {
        self.scene
            .world
            .get::<Graph>(self.scene.entities[0])
            .into_iter()
            .flat_map(|graph| &graph.nodes)
            .filter_map(|node| match &node.op {
                vonk_core::script::Op::Event(name) if !name.chars().any(char::is_control) => {
                    Some(name.as_str())
                }
                _ => None,
            })
    }

    pub fn world_recipe(&self) -> Option<&vonk_core::procedural::Graph> {
        self.scene.world.get(self.scene.entities[0])
    }

    pub fn set_world(&mut self, recipe: Option<&vonk_core::procedural::Graph>) -> Result<()> {
        let mut after = self.scene.document.nodes[0].components.clone();
        if let Some(graph) = recipe {
            graph.validate()?;
            after.insert("world".into(), serde_json::to_value(graph)?);
        } else {
            after.remove("world");
        }
        self.replace_at(0, after)
    }

    pub fn timeline(&self) -> Option<&Timeline> {
        self.scene.world.get::<Timeline>(self.scene.entities[0])
    }

    pub fn set_timeline(&mut self, film: &Timeline) -> Result<()> {
        film.validate()?;
        let mut after = self.scene.document.nodes[0].components.clone();
        after.insert("timeline".into(), serde_json::to_value(film)?);
        self.replace_at(0, after)
    }

    pub fn animated_models(&self, film: &Timeline, time: u32) -> Result<Vec<Matrix4>> {
        let mut values: Vec<[f32; 9]> = self
            .scene
            .document
            .nodes
            .iter()
            .map(|n| {
                std::array::from_fn(|i| {
                    n.components
                        .get(COMPONENTS[i / 3])
                        .and_then(|v| v[i % 3].as_i64())
                        .unwrap_or(if i >= 6 { 100 } else { 0 }) as f32
                })
            })
            .collect();
        for track in &film.tracks {
            if let Some((node, field)) = binding(track.channel) {
                values.get_mut(node).ok_or("missing timeline node")?[field] =
                    track.sample(time).ok_or("empty track")?;
            }
        }
        let mut ancestors = Vec::new();
        let mut models = Vec::new();
        for (node, v) in self.scene.document.nodes.iter().zip(values) {
            ancestors.truncate(node.depth);
            let parent = ancestors.last().copied().unwrap_or(Matrix4::IDENTITY);
            let local = local_matrix([v[0], v[1], v[2]], [v[3], v[4], v[5]], [v[6], v[7], v[8]]);
            let model = parent * local;
            if model.try_inverse().is_none() {
                return Err("invalid animated transform".into());
            }
            ancestors.push(model);
            models.push(model);
        }
        Ok(models)
    }

    pub fn set_graph(&mut self, graph: &Graph) -> Result<()> {
        graph.validate()?;
        self.change("script", Some(serde_json::to_value(graph)?))
    }

    pub fn run_graph(&mut self, event: &str) -> Result<()> {
        let mut candidate = Scene::build(&self.registry, self.scene.document.clone())?;
        let entity = candidate.entities[self.selected];
        dispatch(&mut candidate.world, entity, event)?;
        self.replace(self.registry.inspect(&candidate.world, entity)?)
    }

    fn edit(&mut self, node: usize, field: usize, values: BTreeMap<String, Value>) -> Result<()> {
        let mut candidate = self.scene.document.clone();
        candidate.nodes[node].components = values;
        let scene = Scene::build(&self.registry, candidate)?;
        self.assets.resolve(&scene.document)?;
        self.scene = scene;
        self.selected = node;
        self.field = field;
        Ok(())
    }

    fn change(&mut self, component: &'static str, after: Option<Value>) -> Result<()> {
        let mut values = self.inspect()?;
        if let Some(v) = after {
            values.insert(component.into(), v);
        } else {
            values.remove(component);
        }
        self.replace(values)
    }

    pub fn properties(&mut self, name: &str, fields: [i64; 9]) -> Result<()> {
        let mut after = self.inspect()?;
        if name != self.rows()[self.selected].1 {
            if name.trim().is_empty() {
                return Err("Enter a name".into());
            }
            after.insert("name".into(), Value::from(name));
        }
        let old = self.fields()?;
        for (i, key) in COMPONENTS.iter().enumerate() {
            let range = i * 3..i * 3 + 3;
            if old[range.clone()] != fields[range.clone()] {
                after.insert(
                    (*key).into(),
                    Value::Array(fields[range].iter().copied().map(Value::from).collect()),
                );
            }
        }
        self.replace(after)
    }

    fn replace(&mut self, after: BTreeMap<String, Value>) -> Result<()> {
        self.replace_at(self.selected, after)
    }
    fn replace_at(&mut self, node: usize, after: BTreeMap<String, Value>) -> Result<()> {
        self.confirm = None;
        let before = self.scene.document.nodes[node].components.clone();
        if before == after {
            return Ok(());
        }
        let (selected, field) = (self.selected, self.field);
        self.edit(node, field, after.clone())?;
        self.selected = selected;
        if self.undo.len() == 128 {
            self.undo.pop_front();
        }
        self.undo.push_back(Change {
            node,
            field,
            before,
            after,
        });
        self.redo.clear();
        Ok(())
    }

    pub fn apply(&mut self, action: Action) -> Result<()> {
        self.confirm = None;
        match action {
            Action::Quit => return Ok(()),
            Action::Select(i) => self.selected = i.min(self.scene.entities.len() - 1),
            Action::Field(i) => self.field = i.min(8),
            Action::Browse(step) => {
                self.page = self
                    .page
                    .saturating_add_signed(step as isize)
                    .min((self.assets.names.len() - 1) / 5);
            }
            Action::Assign(i) => {
                let name = self.assets.names.get(i).ok_or("unknown asset")?;
                self.change("mesh", (i != 0).then(|| Value::from(name.clone())))?;
            }
            Action::Adjust(direction) => {
                let field = self.field;
                let group = field / 3;
                let mut values = self.fields()?;
                values[field] += i64::from(direction) * [1, 15, 10][group];
                let after = Value::Array(
                    values[group * 3..group * 3 + 3]
                        .iter()
                        .copied()
                        .map(Value::from)
                        .collect(),
                );
                self.change(COMPONENTS[group], Some(after))?;
            }
            Action::Undo => {
                if let Some(c) = self.undo.back() {
                    self.edit(c.node, c.field, c.before.clone())?;
                    if let Some(change) = self.undo.pop_back() {
                        self.redo.push(change);
                    }
                }
            }
            Action::Redo => {
                if let Some(c) = self.redo.last() {
                    self.edit(c.node, c.field, c.after.clone())?;
                    if let Some(change) = self.redo.pop() {
                        self.undo.push_back(change);
                    }
                }
            }
            Action::Save => {
                let saved = self
                    .registry
                    .capture(&self.scene.world, self.scene.entities[0])?;
                let bytes = saved.encode()?;
                storage::update(&self.path, || {
                    if storage::read(&self.path, LIMIT)? != self.disk {
                        return Err(io::Error::other("file changed on disk; reload first"));
                    }
                    Ok(Some(bytes.clone()))
                })?;
                self.disk = Some(bytes);
                self.saved = saved;
            }
            Action::Load => {
                let bytes = storage::read(&self.path, LIMIT)?.ok_or("no saved file")?;
                let scene = Scene::build(&self.registry, SceneDocument::decode(&bytes)?)?;
                let mut assets = Assets::scan(&self.path)?;
                assets.resolve(&scene.document)?;
                self.assets = assets;
                self.page = 0;
                self.saved = scene.document.clone();
                self.scene = scene;
                self.disk = Some(bytes);
                self.selected = 0;
                self.field = 0;
                self.undo.clear();
                self.redo.clear();
            }
        }
        Ok(())
    }

    fn click(&self) -> Option<Action> {
        let (x, y) = self.pointer;
        if (12..236).contains(&x) && (100..324).contains(&y) {
            let i = self.first() + usize::try_from(y - 100).ok()? / 32;
            return (i < self.scene.entities.len()).then_some(Action::Select(i));
        }
        if (12..236).contains(&x) && (396..556).contains(&y) {
            let i = self.page * 5 + usize::try_from(y - 396).ok()? / 32;
            return (i < self.assets.names.len()).then_some(Action::Assign(i));
        }
        if (160..236).contains(&x) && (354..390).contains(&y) {
            return Some(Action::Browse(if x < 198 { -1 } else { 1 }));
        }
        if (836..1092).contains(&x) && (184..508).contains(&y) {
            return Some(Action::Field(usize::try_from(y - 184).ok()? / 36));
        }
        if (524..564).contains(&y) && (836..1092).contains(&x) {
            return Some(Action::Adjust(if x < 964 { -1 } else { 1 }));
        }
        if (12..48).contains(&y) && (624..1088).contains(&x) {
            return Some(match (x - 624) / 116 {
                0 => Action::Undo,
                1 => Action::Redo,
                2 => Action::Save,
                _ => Action::Load,
            });
        }
        None
    }

    pub fn event(&mut self, event: Event) -> Result<bool> {
        let action = match event {
            Event::Quit | Event::Button(Button::Key(Key::Escape), true) => Some(Action::Quit),
            Event::Pointer(x, y) => {
                self.pointer = (x, y);
                None
            }
            Event::Focus(false) => {
                self.pointer = (-1, -1);
                self.confirm = None;
                None
            }
            Event::Button(Button::Mouse(1), true) => self.click(),
            Event::Button(Button::Key(key), true) => match key {
                Key::Up => Some(Action::Select(self.selected.saturating_sub(1))),
                Key::Down => Some(Action::Select(self.selected + 1)),
                Key::Space => Some(Action::Field((self.field + 1) % 9)),
                Key::Left => Some(Action::Adjust(-1)),
                Key::Right => Some(Action::Adjust(1)),
                Key::Q => Some(Action::Undo),
                Key::W => Some(Action::Redo),
                Key::S => Some(Action::Save),
                Key::L => Some(Action::Load),
                _ => None,
            },
            _ => None,
        };
        if let Some(a) = action {
            if matches!(a, Action::Quit | Action::Load) && self.dirty() && self.confirm != Some(a) {
                self.confirm = Some(a);
                return Err(if a == Action::Quit {
                    "UNSAVED - ESC AGAIN TO DISCARD"
                } else {
                    "UNSAVED - LOAD AGAIN TO DISCARD"
                }
                .into());
            }
            if a == Action::Quit {
                return Ok(true);
            }
            self.apply(a)?;
        }
        Ok(false)
    }
}

pub fn binding(channel: Channel) -> Option<(usize, usize)> {
    use Channel::{RotateX, RotateY, RotateZ, ScaleX, ScaleY, ScaleZ, X, Y, Z};
    let (node, field) = match channel {
        X(i) => (i, 0),
        Y(i) => (i, 1),
        Z(i) => (i, 2),
        RotateX(i) => (i, 3),
        RotateY(i) => (i, 4),
        RotateZ(i) => (i, 5),
        ScaleX(i) => (i, 6),
        ScaleY(i) => (i, 7),
        ScaleZ(i) => (i, 8),
        _ => return None,
    };
    Some((usize::from(node), field))
}
