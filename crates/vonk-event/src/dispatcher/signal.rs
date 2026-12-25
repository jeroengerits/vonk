use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
};

enum Listener<E> {
    Regular(Box<dyn Fn(&E)>),
    Once(Box<dyn FnOnce(&E)>),
}
type Listeners<E> = RefCell<Vec<Rc<Listener<E>>>>;

fn remove<E>(listeners: &Listeners<E>, listener: &Rc<Listener<E>>) -> bool {
    let mut list = listeners.borrow_mut();
    let before = list.len();
    list.retain(|entry| !Rc::ptr_eq(entry, listener));
    list.len() != before
}

/// Local synchronous notifications in registration order, independent of the live bus.
///
/// Listeners added during an emission start on the next one. Disconnecting a
/// listener before its turn skips it, including when its token goes out of scope.
pub struct Signal<E> {
    listeners: Rc<Listeners<E>>,
    emitting: Cell<bool>,
}

/// Scoped registration. Dropping this token disconnects the listener.
#[must_use = "keep the connection alive for as long as the listener should run"]
pub struct Connection<E> {
    listeners: Weak<Listeners<E>>,
    listener: Weak<Listener<E>>,
}

impl<E> Connection<E> {
    /// Removes this listener and returns whether it was still registered.
    pub fn disconnect(&self) -> bool {
        let (Some(listeners), Some(listener)) = (self.listeners.upgrade(), self.listener.upgrade())
        else {
            return false;
        };
        remove(&listeners, &listener)
    }
}

impl<E> Drop for Connection<E> {
    fn drop(&mut self) {
        self.disconnect();
    }
}

/// A listener tried to emit on its own currently active signal.
#[derive(Debug, PartialEq, Eq)]
pub struct ReentrantEmission;

impl std::fmt::Display for ReentrantEmission {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("finish the active emission before emitting on this signal again")
    }
}

impl std::error::Error for ReentrantEmission {}

struct Emission<'a>(&'a Cell<bool>);

impl Drop for Emission<'_> {
    fn drop(&mut self) {
        self.0.set(false);
    }
}

impl<E> Default for Signal<E> {
    fn default() -> Self {
        Self::new()
    }
}

impl<E> Signal<E> {
    /// Creates an empty signal.
    pub fn new() -> Self {
        Self {
            listeners: Rc::default(),
            emitting: Cell::new(false),
        }
    }

    /// Registers a listener for subsequent emissions while its connection lives.
    pub fn connect(&self, listener: impl Fn(&E) + 'static) -> Connection<E> {
        self.register(Listener::Regular(Box::new(listener)))
    }

    /// Disconnects before invoking the listener, even if it unwinds.
    pub fn connect_once(&self, listener: impl FnOnce(&E) + 'static) -> Connection<E> {
        self.register(Listener::Once(Box::new(listener)))
    }

    fn register(&self, listener: Listener<E>) -> Connection<E> {
        let listener = Rc::new(listener);
        let token = Connection {
            listeners: Rc::downgrade(&self.listeners),
            listener: Rc::downgrade(&listener),
        };
        self.listeners.borrow_mut().push(listener);
        token
    }

    /// Calls connected listeners synchronously.
    ///
    /// # Errors
    /// Returns [`ReentrantEmission`] if this same signal is already emitting.
    ///
    /// # Panics
    /// A listener panic stops delivery and propagates. The signal can emit again
    /// after unwinding, and consumed one-shot listeners stay disconnected.
    pub fn emit(&self, event: &E) -> Result<(), ReentrantEmission> {
        if self.emitting.replace(true) {
            return Err(ReentrantEmission);
        }
        let _emission = Emission(&self.emitting);
        let snapshot: Vec<_> = self.listeners.borrow().iter().map(Rc::downgrade).collect();
        for entry in snapshot {
            let Some(listener) = entry.upgrade() else {
                continue;
            };
            match listener.as_ref() {
                Listener::Regular(call) => call(event),
                Listener::Once(_) => {
                    remove(&self.listeners, &listener);
                    // The snapshot and connection hold only weak references.
                    let Some(Listener::Once(call)) = Rc::into_inner(listener) else {
                        unreachable!("only the active emission owns the removed listener");
                    };
                    call(event);
                }
            }
        }
        Ok(())
    }
}
