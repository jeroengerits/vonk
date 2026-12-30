//! Event graphs for an entity's local `[i32; 3]` position and persistent typed variables.
//!
//! Register [`Graph`] as `script` with the scene registry. Call [`dispatch`]
//! at a simulation boundary. Each invocation has a 256-node execution budget.
use crate::ecs::{Entity, World};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, io};

/// A variable's variant fixes its type for the duration of a run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Datum {
    /// Signed arithmetic register.
    Int(i32),
    /// Predicate register.
    Bool(bool),
}

/// Coordinate of the host's local position component.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Axis {
    /// First coordinate.
    X,
    /// Second coordinate.
    Y,
    /// Third coordinate.
    Z,
}

/// A snapshot of the widget value at the time the event fired.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Payload {
    /// An activation without a value, including ordinary script events.
    Trigger,
    /// An integer percentage from 0 through 100.
    Slider(i32),
    /// A single line of up to 32 Unicode scalar values.
    Text(String),
}

fn valid_text(s: &str) -> bool {
    s.len() <= 128 && s.chars().count() <= 32 && !s.chars().any(char::is_control)
}

/// Typed operations. Variable operands are zero-based indices into [`Graph::variables`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Op {
    /// Named entry point with no incoming edges.
    Event(String),
    /// Copy the current slider percentage into an integer register.
    Slider(usize),
    /// Compare the exact submitted text with a literal and set a predicate register.
    TextEquals(String, usize),
    /// Copy a coordinate to an integer variable.
    Read(Axis, usize),
    /// Copy an integer variable to a coordinate.
    Write(Axis, usize),
    /// Assign a literal to an integer variable.
    Set(usize, i32),
    /// Add a signed literal, aborting on overflow.
    Add(usize, i32),
    /// Compare an integer variable with a literal and store the result in a boolean.
    Less(usize, i32, usize),
    /// Follow `next` for true or `otherwise` for false.
    Branch(usize),
}

/// A visual instruction. Missing output links end the invocation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Node {
    /// Editor coordinates in pixels.
    pub at: [i32; 2],
    /// Operation and typed operands.
    pub op: Op,
    /// Normal successor index.
    pub next: Option<usize>,
    /// False successor, available only on branches.
    pub otherwise: Option<usize>,
}

/// A serializable ECS component containing instructions and current variable values.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Graph {
    /// Only version one is supported.
    pub version: u8,
    /// Up to 64 entity-local variables.
    pub variables: Vec<Datum>,
    /// Up to 256 instructions in stable index order.
    pub nodes: Vec<Node>,
}

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.to_owned())
}
impl Graph {
    /// Checks types, destinations, event uniqueness and graph limits, including unreachable nodes.
    ///
    /// # Errors
    /// Returns invalid data for unsupported versions, oversized graphs or malformed instructions.
    pub fn validate(&self) -> io::Result<()> {
        if self.version != 1 || self.variables.len() > 64 || self.nodes.len() > 256 {
            return Err(invalid("unsupported graph version or size"));
        }
        let int = |i: usize| matches!(self.variables.get(i), Some(Datum::Int(_)));
        let flag = |i: usize| matches!(self.variables.get(i), Some(Datum::Bool(_)));
        let mut events = BTreeSet::new();
        for (index, n) in self.nodes.iter().enumerate() {
            let valid = match n.op {
                Op::Event(ref name) => {
                    !name.trim().is_empty() && name.len() <= 64 && events.insert(name)
                }
                Op::Slider(i)
                | Op::Read(_, i)
                | Op::Write(_, i)
                | Op::Add(i, _)
                | Op::Set(i, _) => int(i),
                Op::TextEquals(ref literal, b) => valid_text(literal) && flag(b),
                Op::Less(i, _, b) => int(i) && flag(b),
                Op::Branch(b) => flag(b),
            };
            if !valid {
                return Err(invalid(&format!(
                    "node {index}: invalid event or variable type"
                )));
            }
            if n.otherwise.is_some() && !matches!(n.op, Op::Branch(_))
                || [n.next, n.otherwise].into_iter().flatten().any(|i| {
                    self.nodes
                        .get(i)
                        .is_none_or(|d| matches!(d.op, Op::Event(_)))
                })
            {
                return Err(invalid(&format!("node {index}: invalid flow link")));
            }
        }
        Ok(())
    }

    /// Decodes and validates a standalone JSON graph.
    ///
    /// # Errors
    /// Rejects documents over 256 KiB, malformed JSON and invalid graphs.
    pub fn decode(bytes: &[u8]) -> io::Result<Self> {
        if bytes.len() > 256 * 1024 {
            return Err(invalid("graph exceeds byte limit"));
        }
        let graph: Self = serde_json::from_slice(bytes)?;
        graph.validate()?;
        Ok(graph)
    }

    /// Serializes the current variables, links and layout as indented JSON.
    ///
    /// # Errors
    /// Fails for invalid graphs or JSON serialization errors.
    pub fn encode(&self) -> io::Result<Vec<u8>> {
        self.validate()?;
        let bytes = serde_json::to_vec_pretty(self)?;
        if bytes.len() > 256 * 1024 {
            return Err(invalid("graph exceeds byte limit"));
        }
        Ok(bytes)
    }
}

/// Executes one named event atomically and returns the number of visited nodes.
///
/// Missing positions read as zero and materialize only on a write.
/// A failed invocation preserves both the position and all variables.
///
/// # Errors
/// Rejects absent graphs or events, invalid links or operands, arithmetic
/// overflow, ECS errors and executions longer than 256 instructions.
pub fn dispatch(world: &mut World, entity: Entity, event: &str) -> io::Result<usize> {
    dispatch_with_payload(world, entity, event, &Payload::Trigger)
}

/// Runs a named event with a value scoped to this invocation.
///
/// The returned count includes the event node. Graphs that ignore the
/// payload behave as in [`dispatch`]. A failed call preserves the position
/// and variables even when an earlier node wrote to them.
///
/// # Errors
/// Returns the errors of [`dispatch`], or rejects out-of-range values,
/// invalid text and executed payload nodes with a mismatched input type.
pub fn dispatch_with_payload(
    world: &mut World,
    entity: Entity,
    event: &str,
    payload: &Payload,
) -> io::Result<usize> {
    match payload {
        Payload::Slider(n) if !(0..=100).contains(n) => {
            return Err(invalid("slider outside 0..=100"));
        }
        Payload::Text(s) if !valid_text(s) => return Err(invalid("invalid submitted text")),
        _ => {}
    }
    let graph = world
        .get::<Graph>(entity)
        .ok_or_else(|| invalid("missing script component"))?;
    graph.validate()?;
    let mut pc = Some(
        graph
            .nodes
            .iter()
            .position(|n| matches!(&n.op,Op::Event(s) if s==event))
            .ok_or_else(|| invalid("unknown event"))?,
    );
    let mut vars = graph.variables.clone();
    let mut pos = world.get::<[i32; 3]>(entity).copied().unwrap_or_default();
    let mut written = false;
    let mut steps = 0;
    while let Some(i) = pc {
        if steps == 256 {
            return Err(invalid("script execution limit reached"));
        }
        steps += 1;
        let n = &graph.nodes[i];
        pc = n.next;
        let number = |j: usize| match vars[j] {
            Datum::Int(x) => Ok(x),
            Datum::Bool(_) => Err(invalid("expected integer")),
        };
        match n.op {
            Op::Event(_) => {}
            Op::Slider(j) => {
                let Payload::Slider(value) = payload else {
                    return Err(invalid("expected slider payload"));
                };
                vars[j] = Datum::Int(*value);
            }
            Op::TextEquals(ref literal, b) => {
                let Payload::Text(value) = payload else {
                    return Err(invalid("expected submitted text"));
                };
                vars[b] = Datum::Bool(value == literal);
            }
            Op::Read(a, j) => vars[j] = Datum::Int(pos[a as usize]),
            Op::Write(a, j) => {
                pos[a as usize] = number(j)?;
                written = true;
            }
            Op::Set(j, v) => vars[j] = Datum::Int(v),
            Op::Add(j, v) => {
                vars[j] = Datum::Int(
                    number(j)?
                        .checked_add(v)
                        .ok_or_else(|| invalid("integer overflow"))?,
                )
            }
            Op::Less(j, v, b) => vars[b] = Datum::Bool(number(j)? < v),
            Op::Branch(b) => {
                if vars[b] == Datum::Bool(false) {
                    pc = n.otherwise;
                }
            }
        }
    }
    if written {
        world.insert(entity, pos).map_err(io::Error::other)?;
    }
    world
        .get_mut::<Graph>(entity)
        .ok_or_else(|| invalid("missing script component"))?
        .variables = vars;
    Ok(steps)
}
