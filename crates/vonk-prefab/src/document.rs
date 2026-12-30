//! Editable scene trees with explicit, stable component names.

use super::{Entity, Prefab, World};
use serde::de::{DeserializeOwned, Error, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
pub use serde_json::Value;
use std::{any::TypeId, collections::BTreeMap, fmt};

const MAX_BYTES: usize = 8 * 1024 * 1024;
const MAX_NODES: usize = 65536;
const MAX_DEPTH: usize = 64;

/// A schema, registration or component conversion failure.
#[derive(Debug)]
pub struct DocumentError(String);

impl fmt::Display for DocumentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for DocumentError {}

fn invalid(message: impl fmt::Display) -> DocumentError {
    DocumentError(message.to_string())
}

/// A single entity in preorder, with editable JSON properties keyed by component name.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SceneNode {
    /// Number of ancestors within this document.
    pub depth: usize,
    /// Registered names and their serialized values.
    pub components: BTreeMap<String, Value>,
}

/// A version-one hierarchy with a single root and up to 65,536 nodes.
///
/// ```
/// use vonk_prefab::{Registry, SceneDocument};
/// let bytes = br#"{"version":1,"nodes":[{"depth":0,"components":{"hp":5}}]}"#;
/// let mut registry = Registry::default();
/// registry.register::<u32>("hp")?;
/// let template = registry.compile(&SceneDocument::decode(bytes)?)?;
/// let mut world = vonk_ecs::World::default();
/// let root = template.spawn(&mut world)?;
/// assert_eq!(world.get::<u32>(root), Some(&5));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SceneDocument {
    version: u32,
    /// Root first, then each child's complete subtree in spawn order.
    pub nodes: Vec<SceneNode>,
}

impl SceneDocument {
    fn validate(&self) -> Result<(), DocumentError> {
        if self.version != 1 {
            return Err(invalid(format!(
                "unsupported scene version {}",
                self.version
            )));
        }
        if !(1..=MAX_NODES).contains(&self.nodes.len()) {
            return Err(invalid("scene must contain 1 to 65536 nodes"));
        }
        let mut next = 0;
        for (i, node) in self.nodes.iter().enumerate() {
            if (i == 0) != (node.depth == 0) || node.depth > next || node.depth > MAX_DEPTH {
                return Err(invalid(format!("invalid depth at node {i}")));
            }
            next = node.depth + 1;
        }
        Ok(())
    }

    /// Reads a UTF-8 scene independently of the game's component registry.
    ///
    /// # Errors
    /// Rejects inputs over 8 MiB, duplicate keys, malformed JSON, unknown schemas,
    /// invalid preorder trees and depths greater than 64.
    pub fn decode(bytes: &[u8]) -> Result<Self, DocumentError> {
        if bytes.len() > MAX_BYTES {
            return Err(invalid("scene exceeds 8 MiB"));
        }
        let Unique(value) = serde_json::from_slice(bytes).map_err(invalid)?;
        let scene: Self = serde_json::from_value(value).map_err(invalid)?;
        scene.validate()?;
        Ok(scene)
    }

    /// Writes a deterministic, indented JSON scene.
    ///
    /// # Errors
    /// Rejects invalid trees and data outside the decoder's limits.
    pub fn encode(&self) -> Result<Vec<u8>, DocumentError> {
        self.validate()?;
        let bytes = serde_json::to_vec_pretty(self).map_err(invalid)?;
        Self::decode(&bytes)?;
        Ok(bytes)
    }
}

struct Codec {
    id: TypeId,
    read: fn(&World, Entity) -> serde_json::Result<Option<Value>>,
    apply: fn(Prefab, &Value) -> Result<Prefab, DocumentError>,
}

/// Opt-in reflection for cloneable ECS components with lossless JSON representations.
#[derive(Default)]
pub struct Registry(BTreeMap<String, Codec>);

impl Registry {
    /// Binds a persistent name to one Rust component type.
    ///
    /// # Errors
    /// Rejects blank names, duplicate names and aliases for registered types.
    pub fn register<T: Clone + Serialize + DeserializeOwned + 'static>(
        &mut self,
        name: &str,
    ) -> Result<(), DocumentError> {
        let id = TypeId::of::<T>();
        if name.trim().is_empty()
            || self.0.contains_key(name)
            || self.0.values().any(|c| c.id == id)
        {
            return Err(invalid(format!(
                "invalid or duplicate component registration: {name}"
            )));
        }
        self.0.insert(
            name.into(),
            Codec {
                id,
                read: |world, e| world.get::<T>(e).map(serde_json::to_value).transpose(),
                apply: |template, value| {
                    let component: T = serde_json::from_value(value.clone()).map_err(invalid)?;
                    if serde_json::to_value(&component).map_err(invalid)? != *value {
                        return Err(invalid("component would lose or change fields"));
                    }
                    Ok(template.with(component))
                },
            },
        );
        Ok(())
    }

    /// Reflects only registered components present on a live entity.
    ///
    /// # Errors
    /// Rejects stale entities and component serialization failures.
    pub fn inspect(
        &self,
        world: &World,
        entity: Entity,
    ) -> Result<BTreeMap<String, Value>, DocumentError> {
        if !world.contains(entity) {
            return Err(invalid("stale scene entity"));
        }
        let mut values = BTreeMap::new();
        for (name, codec) in &self.0 {
            if let Some(value) =
                (codec.read)(world, entity).map_err(|e| invalid(format!("{name}: {e}")))?
            {
                values.insert(name.clone(), value);
            }
        }
        Ok(values)
    }

    /// Captures only registered components of one entity, excluding descendants.
    ///
    /// # Errors
    /// Rejects stale handles and component serialization failures.
    pub fn capture_entity(
        &self,
        world: &World,
        entity: Entity,
    ) -> Result<SceneDocument, DocumentError> {
        Ok(SceneDocument {
            version: 1,
            nodes: vec![SceneNode {
                depth: 0,
                components: self.inspect(world, entity)?,
            }],
        })
    }

    /// Saves registered components and descendant links in ECS sibling order.
    ///
    /// # Errors
    /// Rejects stale roots, serialization failures and trees outside the node or depth limits.
    pub fn capture(&self, world: &World, root: Entity) -> Result<SceneDocument, DocumentError> {
        let mut nodes = Vec::new();
        let mut pending = vec![(root, 0)];
        while let Some((entity, depth)) = pending.pop() {
            if nodes.len() == MAX_NODES || depth > MAX_DEPTH {
                return Err(invalid("scene hierarchy exceeds document limits"));
            }
            nodes.push(SceneNode {
                depth,
                components: self.inspect(world, entity)?,
            });
            let start = pending.len();
            pending.extend(vonk_hierarchy::children(world, entity).map(|child| (child, depth + 1)));
            pending[start..].reverse();
        }
        Ok(SceneDocument { version: 1, nodes })
    }

    /// Builds a reusable template without allocating entities in the live world.
    ///
    /// # Errors
    /// Rejects invalid trees, unknown names and values that fail a typed JSON round trip.
    pub fn compile(&self, scene: &SceneDocument) -> Result<Prefab, DocumentError> {
        scene.validate()?;
        let mut stack: Vec<(usize, Prefab)> = Vec::new();
        for (i, node) in scene.nodes.iter().enumerate().rev() {
            let mut template = Prefab::default();
            for (name, value) in &node.components {
                let codec = self
                    .0
                    .get(name)
                    .ok_or_else(|| invalid(format!("node {i}: unknown component {name}")))?;
                template = (codec.apply)(template, value)
                    .map_err(|e| invalid(format!("node {i}, {name}: {e}")))?;
            }
            while stack.last().is_some_and(|(depth, _)| *depth > node.depth) {
                if let Some((_, child)) = stack.pop() {
                    template = template.child(child);
                }
            }
            stack.push((node.depth, template));
        }
        stack
            .pop()
            .map(|(_, root)| root)
            .ok_or_else(|| invalid("missing root"))
    }
}

// Parsing straight into Value would silently replace earlier keys, including inside arrays.
struct Unique(Value);
impl<'de> Deserialize<'de> for Unique {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct Check;
        impl<'de> Visitor<'de> for Check {
            type Value = Unique;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a JSON value with unique keys")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Unique, A::Error> {
                let mut out = serde_json::Map::new();
                while let Some(key) = map.next_key::<String>()? {
                    if out.contains_key(&key) {
                        return Err(A::Error::custom(format!("duplicate key {key}")));
                    }
                    out.insert(key, map.next_value::<Unique>()?.0);
                }
                Ok(Unique(Value::Object(out)))
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Unique, A::Error> {
                let mut out = Vec::new();
                while let Some(Unique(value)) = seq.next_element()? {
                    out.push(value);
                }
                Ok(Unique(Value::Array(out)))
            }
            fn visit_unit<E>(self) -> Result<Unique, E> {
                Ok(Unique(Value::Null))
            }
            fn visit_bool<E>(self, v: bool) -> Result<Unique, E> {
                Ok(Unique(v.into()))
            }
            fn visit_str<E>(self, v: &str) -> Result<Unique, E> {
                Ok(Unique(v.into()))
            }
            fn visit_i64<E>(self, v: i64) -> Result<Unique, E> {
                Ok(Unique(v.into()))
            }
            fn visit_u64<E>(self, v: u64) -> Result<Unique, E> {
                Ok(Unique(v.into()))
            }
            fn visit_f64<E>(self, v: f64) -> Result<Unique, E> {
                Ok(Unique(v.into()))
            }
        }
        d.deserialize_any(Check)
    }
}
