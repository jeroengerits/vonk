use crate::Entity;
use std::any::Any;
pub(crate) trait Erased: Any {
    fn erase(&mut self, e: Entity);
}

impl dyn Erased {
    pub(crate) fn typed<T: 'static>(&self) -> &Storage<T> {
        (self as &dyn Any)
            .downcast_ref()
            .expect("component TypeId must match its storage")
    }

    pub(crate) fn typed_mut<T: 'static>(&mut self) -> &mut Storage<T> {
        (self as &mut dyn Any)
            .downcast_mut()
            .expect("component TypeId must match its storage")
    }
}

pub(crate) struct Storage<T> {
    rows: Vec<(Entity, T)>,
    indices: Vec<Option<usize>>,
}
impl<T: 'static> Erased for Storage<T> {
    fn erase(&mut self, e: Entity) {
        self.remove(e);
    }
}
impl<T> Storage<T> {
    pub fn new() -> Self {
        Self {
            rows: vec![],
            indices: vec![],
        }
    }
    fn index(&self, e: Entity) -> Option<usize> {
        let i = (*self.indices.get(e.index())?)?;
        (self.rows[i].0 == e).then_some(i)
    }
    pub fn get(&self, e: Entity) -> Option<&T> {
        Some(&self.rows[self.index(e)?].1)
    }
    pub fn get_mut(&mut self, e: Entity) -> Option<&mut T> {
        let i = self.index(e)?;
        Some(&mut self.rows[i].1)
    }
    pub fn insert(&mut self, e: Entity, v: T) -> Option<T> {
        if let Some(old) = self.get_mut(e) {
            return Some(std::mem::replace(old, v));
        }
        if e.index() >= self.indices.len() {
            self.indices.resize(e.index() + 1, None);
        }
        self.indices[e.index()] = Some(self.rows.len());
        self.rows.push((e, v));
        None
    }
    pub fn remove(&mut self, e: Entity) -> Option<T> {
        let i = self.index(e)?;
        self.indices[e.index()] = None;
        let (_, value) = self.rows.swap_remove(i);
        if let Some((moved, _)) = self.rows.get(i) {
            self.indices[moved.index()] = Some(i);
        }
        Some(value)
    }
}
