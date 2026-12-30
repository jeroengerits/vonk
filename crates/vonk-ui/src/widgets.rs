//! Retained widgets with logical pixel layout, focus, capture and clipped drawing commands.
//!
//! ```
//! use vonk_ui::widgets::{Change,Input,Ui,Widget};
//! let mut ui = Ui::new(Widget::Button(7,"Play".into())).unwrap();
//! ui.layout(120,40);
//! ui.input(Input::Next);
//! assert_eq!(ui.input(Input::Activate),Some(Change::Click(7)));
//! ```
use std::collections::BTreeMap;

/// A widget tree. Interactive leaves require unique IDs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Widget {
    /// Equal-width children with eight-pixel gutters.
    Row(Vec<Self>),
    /// Row that stacks vertically below the given container width.
    Responsive(u32, Vec<Self>),
    /// Equal-height children with eight-pixel gutters.
    Column(Vec<Self>),
    /// Two children: expanding content and a fixed-height footer in pixels.
    Footer(i32, Vec<Self>),
    /// Vertical viewport with a fixed item height in pixels and eight-pixel spacing.
    Scroll(i32, Vec<Self>),
    /// Static single-line caption.
    Label(String),
    /// ID and caption.
    Button(u32, String),
    /// ID, caption, inclusive minimum, maximum and current integer value.
    Slider(u32, String, i32, i32, i32),
    /// ID, single-line contents and maximum number of Unicode scalar values.
    Text(u32, String, usize),
}

/// Logical pixel bounds, excluding the right and bottom edges.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect {
    /// Left.
    pub x: i32,
    /// Top.
    pub y: i32,
    /// Width.
    pub w: i32,
    /// Height.
    pub h: i32,
}
impl Rect {
    fn contains(self, x: i32, y: i32) -> bool {
        (self.x..self.x + self.w).contains(&x) && (self.y..self.y + self.h).contains(&y)
    }
    fn clip(self, b: Self) -> Self {
        let x = self.x.max(b.x);
        let y = self.y.max(b.y);
        Self {
            x,
            y,
            w: ((self.x + self.w).min(b.x + b.w) - x).max(0),
            h: ((self.y + self.h).min(b.y + b.h) - y).max(0),
        }
    }
}

/// RGB colors for all widgets in a paint pass.
#[derive(Clone, Copy, Debug)]
pub struct Theme {
    /// Idle control fill.
    pub surface: [u8; 3],
    /// Hovered or pressed control fill.
    pub hover: [u8; 3],
    /// Focus border, caret and slider fill.
    pub accent: [u8; 3],
    /// Captions and values.
    pub ink: [u8; 3],
}
impl Default for Theme {
    fn default() -> Self {
        Self {
            surface: [32, 44, 61],
            hover: [49, 68, 88],
            accent: [104, 232, 193],
            ink: [234, 241, 249],
        }
    }
}

/// Ordered drawing commands for an RGB renderer.
#[derive(Debug, PartialEq, Eq)]
pub enum Paint {
    /// Clipped rectangle and fill color.
    Fill(Rect, [u8; 3]),
    /// Top-left position, single line and ink. Use a 12×14 monospace cell.
    Text(i32, i32, String, [u8; 3]),
}

/// One transition. Forward events in arrival order, including pointer releases.
#[derive(Clone, Copy, Debug)]
pub enum Input<'a> {
    /// Pointer motion in layout coordinates.
    Move(i32, i32),
    /// Primary press.
    Down(i32, i32),
    /// Primary release.
    Up(i32, i32),
    /// Pointer position and vertical pixel delta, positive toward later rows.
    Wheel(i32, i32, i32),
    /// Focus the next control, wrapping in tree order.
    Next,
    /// Focus the preceding control.
    Previous,
    /// Activate a button or submit a text field.
    Activate,
    /// Decrease a slider or move the caret left.
    Left,
    /// Increase a slider or move the caret right.
    Right,
    /// Insert committed text, ignoring control characters.
    Insert(&'a str),
    /// Remove one scalar before the caret.
    Backspace,
    /// Cancel capture and clear keyboard focus.
    Blur,
}

/// Application notification carrying a widget ID.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    /// Button activation.
    Click(u32),
    /// Slider or text value changed.
    Edited(u32),
    /// Enter in a text field.
    Submit(u32),
}

struct Node {
    widget: Widget,
    children: Vec<usize>,
    parent: Option<usize>,
    id: Option<u32>,
    rect: Rect,
    clip: Rect,
    offset: i32,
    limit: i32,
}

/// Layout and interaction state for one retained tree.
pub struct Ui {
    nodes: Vec<Node>,
    ids: BTreeMap<u32, usize>,
    order: Vec<u32>,
    focus: Option<u32>,
    capture: Option<u32>,
    pointer: (i32, i32),
    caret: usize,
    size: (i32, i32),
}

impl Ui {
    /// Builds a tree or returns `None` for invalid controls, duplicate IDs or excessive size.
    ///
    /// Supports 4096 nodes, 64 levels, 1–16384 pixel rows and 65536 scalars per input.
    pub fn new(root: Widget) -> Option<Self> {
        let mut ui = Self {
            nodes: vec![],
            ids: BTreeMap::new(),
            order: vec![],
            focus: None,
            capture: None,
            pointer: (-1, -1),
            caret: 0,
            size: (0, 0),
        };
        ui.add(root, None, 1)?;
        Some(ui)
    }
    fn add(&mut self, mut widget: Widget, parent: Option<usize>, depth: usize) -> Option<usize> {
        let index = self.nodes.len();
        if index >= 4096 || depth > 64 {
            return None;
        }
        let mut id = None;
        let mut children = Vec::new();
        match &mut widget {
            Widget::Scroll(h, _) if !(1..=16384).contains(h) => return None,
            Widget::Footer(h, v) if !(1..=16384).contains(h) || v.len() != 2 => return None,
            Widget::Responsive(_, v)
            | Widget::Footer(_, v)
            | Widget::Scroll(_, v)
            | Widget::Row(v)
            | Widget::Column(v) => children = std::mem::take(v),
            Widget::Slider(_, _, min, max, v) if *min >= *max || *v < *min || *v > *max => {
                return None;
            }
            Widget::Text(_, s, n)
                if *n > 65536 || s.chars().count() > *n || s.chars().any(char::is_control) =>
            {
                return None;
            }
            Widget::Button(i, _) | Widget::Slider(i, ..) | Widget::Text(i, ..) => {
                if self.ids.insert(*i, index).is_some() {
                    return None;
                }
                self.order.push(*i);
                id = Some(*i);
            }
            Widget::Label(_) => {}
        }
        self.nodes.push(Node {
            widget,
            children: vec![],
            parent,
            id,
            rect: Rect::default(),
            clip: Rect::default(),
            offset: 0,
            limit: 0,
        });
        for child in children {
            let i = self.add(child, Some(index), depth + 1)?;
            self.nodes[index].children.push(i);
        }
        Some(index)
    }
    /// Borrows an interactive leaf, including its latest value.
    pub fn widget(&self, id: u32) -> Option<&Widget> {
        Some(&self.nodes[*self.ids.get(&id)?].widget)
    }
    /// Returns logical bounds before clipping, including offscreen scroll rows.
    pub fn bounds(&self, id: u32) -> Option<Rect> {
        Some(self.nodes[*self.ids.get(&id)?].rect)
    }
    /// Returns the control receiving keyboard input.
    pub fn focus(&self) -> Option<u32> {
        self.focus
    }
    /// Reflows the tree within a viewport of up to one million pixels per axis.
    pub fn layout(&mut self, width: i32, height: i32) {
        self.size = (width.clamp(0, 1_000_000), height.clamp(0, 1_000_000));
        self.reflow();
        self.reveal();
    }
    fn reflow(&mut self) {
        let r = Rect {
            x: 0,
            y: 0,
            w: self.size.0,
            h: self.size.1,
        };
        self.place(0, r, r);
    }
    fn place(&mut self, i: usize, r: Rect, clip: Rect) {
        let node = &mut self.nodes[i];
        node.rect = r;
        node.clip = r.clip(clip);
        let clip = node.clip;
        let n = node.children.len() as i32;
        if n == 0 {
            return;
        }
        if let Widget::Footer(h, _) = node.widget {
            let h = h.min(r.h);
            let top = node.children[0];
            let bottom = node.children[1];
            self.place(
                top,
                Rect {
                    h: (r.h - h - 8).max(0),
                    ..r
                },
                clip,
            );
            self.place(
                bottom,
                Rect {
                    y: r.y + r.h - h,
                    h,
                    ..r
                },
                clip,
            );
            return;
        }
        let row = matches!(node.widget, Widget::Row(_))
            || matches!(node.widget,Widget::Responsive(min,_) if r.w.unsigned_abs()>=min);
        let extent = if row { r.w } else { r.h };
        let gap = 8.min(extent / n);
        let room = extent - gap * (n - 1);
        let scroll = if let Widget::Scroll(h, _) = node.widget {
            node.limit = ((h + 8) * n - 8 - r.h).max(0);
            node.offset = node.offset.min(node.limit);
            Some((h, node.offset))
        } else {
            None
        };
        let split = |k: i32| (i64::from(room) * i64::from(k) / i64::from(n)) as i32;
        for k in 0..n {
            let mut child = r;
            let pos = split(k) + gap * k;
            let size = split(k + 1) - split(k);
            if let Some((h, offset)) = scroll {
                child.y += k * (h + 8) - offset;
                child.h = h;
                child.w = (child.w - 8).max(0);
            } else if row {
                child.x += pos;
                child.w = size;
            } else {
                child.y += pos;
                child.h = size;
            }
            let key = self.nodes[i].children[k.unsigned_abs() as usize];
            self.place(key, child, clip);
        }
    }
    fn reveal(&mut self) {
        let Some(id) = self.focus else { return };
        let i = self.ids[&id];
        let mut parent = self.nodes[i].parent;
        while let Some(p) = parent {
            let r = self.nodes[i].rect;
            let node = &mut self.nodes[p];
            parent = node.parent;
            if node.limit > 0 {
                let dy = r.y - node.rect.y;
                let shift = if dy < 0 {
                    dy
                } else {
                    (dy + r.h - node.rect.h).max(0)
                };
                node.offset = (node.offset + shift).clamp(0, node.limit);
                self.reflow();
            }
        }
    }
    fn hit(&self, x: i32, y: i32) -> Option<u32> {
        self.nodes
            .iter()
            .rev()
            .find(|n| n.id.is_some() && n.clip.contains(x, y))?
            .id
    }
    fn select(&mut self, id: Option<u32>) {
        self.focus = id;
        self.caret = match id.and_then(|id| self.widget(id)) {
            Some(Widget::Text(_, s, _)) => s.chars().count(),
            _ => 0,
        };
    }
    fn slide(&mut self, id: u32, x: i32) -> Option<Change> {
        let n = &mut self.nodes[self.ids[&id]];
        let Widget::Slider(_, _, lo, hi, value) = &mut n.widget else {
            return None;
        };
        let w = (n.rect.w - 17).max(1);
        let dx = (x.saturating_sub(n.rect.x + 8)).clamp(0, w);
        let t = f64::from(dx) / f64::from(w);
        let next = (f64::from(*lo) + (f64::from(*hi) - f64::from(*lo)) * t).round() as i32;
        (next != std::mem::replace(value, next)).then_some(Change::Edited(id))
    }
    /// Handles one transition and returns a notification when application state changed.
    pub fn input(&mut self, event: Input<'_>) -> Option<Change> {
        match event {
            Input::Blur => {
                self.select(None);
                self.capture = None;
                self.pointer = (-1, -1);
            }
            Input::Down(x, y) => {
                self.pointer = (x, y);
                self.capture = self.hit(x, y);
                if self.focus != self.capture {
                    self.select(self.capture);
                }
                let id = self.capture?;
                if let Some(Widget::Text(_, s, _)) = self.widget(id) {
                    let r = self.bounds(id)?;
                    let start = self.text_start(id, s, r.w);
                    self.caret = (start + (x - r.x - 2).max(0).unsigned_abs() as usize / 12)
                        .min(s.chars().count());
                }
                return self.slide(id, x);
            }
            Input::Move(x, y) => {
                self.pointer = (x, y);
                return self.slide(self.capture?, x);
            }
            Input::Up(x, y) => {
                self.pointer = (x, y);
                let id = self.capture.take()?;
                if self.hit(x, y) == Some(id) && matches!(self.widget(id), Some(Widget::Button(..)))
                {
                    return Some(Change::Click(id));
                }
                return self.slide(id, x);
            }
            Input::Wheel(x, y, delta) => {
                self.pointer = (x, y);
                for n in self.nodes.iter_mut().rev() {
                    if n.limit > 0 && n.clip.contains(x, y) {
                        let offset = n.offset.saturating_add(delta).clamp(0, n.limit);
                        if offset != n.offset {
                            n.offset = offset;
                            break;
                        }
                    }
                }
                self.reflow();
            }
            Input::Next | Input::Previous => {
                let count = self.order.len();
                if count == 0 {
                    return None;
                }
                let current = self.order.iter().position(|id| Some(*id) == self.focus);
                let i = if matches!(event, Input::Next) {
                    current.map_or(0, |i| (i + 1) % count)
                } else {
                    (current.unwrap_or(0) + count - 1) % count
                };
                self.select(Some(self.order[i]));
                self.reveal();
            }
            _ => {
                let id = self.focus?;
                self.reveal();
                match (&mut self.nodes[self.ids[&id]].widget, event) {
                    (Widget::Button(..), Input::Activate) => return Some(Change::Click(id)),
                    (Widget::Slider(_, _, lo, hi, v), Input::Left | Input::Right) => {
                        let next = v
                            .saturating_add(if matches!(event, Input::Right) { 1 } else { -1 })
                            .clamp(*lo, *hi);
                        if next != *v {
                            *v = next;
                            return Some(Change::Edited(id));
                        }
                    }
                    (Widget::Text(_, s, limit), key) => {
                        let len = s.chars().count();
                        let byte = |i| s.char_indices().nth(i).map_or(s.len(), |(b, _)| b);
                        match key {
                            Input::Activate => return Some(Change::Submit(id)),
                            Input::Left => self.caret = self.caret.saturating_sub(1),
                            Input::Right => self.caret = (self.caret + 1).min(len),
                            Input::Backspace if self.caret > 0 => {
                                self.caret -= 1;
                                s.remove(byte(self.caret));
                                return Some(Change::Edited(id));
                            }
                            Input::Insert(text) => {
                                let add: String = text
                                    .chars()
                                    .filter(|c| !c.is_control())
                                    .take(*limit - len)
                                    .collect();
                                if !add.is_empty() {
                                    s.insert_str(byte(self.caret), &add);
                                    self.caret += add.chars().count();
                                    return Some(Change::Edited(id));
                                }
                            }
                            _ => {}
                        }
                    }
                    _ => {}
                }
            }
        }
        None
    }
    fn text_start(&self, id: u32, s: &str, width: i32) -> usize {
        let end = if self.focus == Some(id) {
            self.caret
        } else {
            s.chars().count()
        };
        end.saturating_sub((width - 18).max(0).unsigned_abs() as usize / 12)
    }
    /// Produces clipped draw operations in tree order with a focus border and caret.
    pub fn paint(&self, theme: &Theme) -> Vec<Paint> {
        let mut out = Vec::new();
        let hover = self.hit(self.pointer.0, self.pointer.1);
        for n in &self.nodes {
            let r = n.rect;
            let c = n.clip;
            if c.w == 0 || c.h == 0 {
                continue;
            }
            let mut fill = |rect: Rect, color| {
                let b = rect.clip(c);
                if b.w > 0 && b.h > 0 {
                    out.push(Paint::Fill(b, color));
                }
            };
            if n.limit > 0 {
                let total = r.h + n.limit;
                let h = ((i64::from(r.h) * i64::from(r.h) / i64::from(total)) as i32).max(4);
                let y =
                    r.y + (i64::from(n.offset) * i64::from(r.h - h) / i64::from(n.limit)) as i32;
                fill(
                    Rect {
                        x: r.x + r.w - 3,
                        y,
                        w: 3,
                        h,
                    },
                    theme.accent,
                );
            }
            let focused = n.id.is_some() && n.id == self.focus;
            if n.id.is_some() {
                if focused {
                    fill(r, theme.accent);
                }
                let d = if focused { 2 } else { 0 };
                fill(
                    Rect {
                        x: r.x + d,
                        y: r.y + d,
                        w: r.w - 2 * d,
                        h: r.h - 2 * d,
                    },
                    if n.id == hover || n.id == self.capture {
                        theme.hover
                    } else {
                        theme.surface
                    },
                );
            }
            let mut y = r.y + (r.h - 14) / 2;
            let mut start = 0;
            let caption = match &n.widget {
                Widget::Button(_, s) | Widget::Label(s) => s.clone(),
                Widget::Slider(_, s, min, max, v) => {
                    y -= 4;
                    let t = (f64::from(*v) - f64::from(*min)) / (f64::from(*max) - f64::from(*min));
                    let track = Rect {
                        x: r.x + 8,
                        y: r.y + r.h - 9,
                        w: (r.w - 16).max(0),
                        h: 3,
                    };
                    fill(track, theme.hover);
                    let w = (t * f64::from(track.w)).round() as i32;
                    fill(Rect { w, ..track }, theme.accent);
                    fill(
                        Rect {
                            x: track.x + w - 3,
                            y: track.y - 3,
                            w: 6,
                            h: 9,
                        },
                        theme.accent,
                    );
                    format!("{s}  {v}")
                }
                Widget::Text(id, s, _) => {
                    start = self.text_start(*id, s, r.w);
                    if focused {
                        fill(
                            Rect {
                                x: r.x + 8 + 12 * (self.caret - start) as i32,
                                y: y - 2,
                                w: 2,
                                h: 18,
                            },
                            theme.accent,
                        );
                    }
                    s.clone()
                }
                _ => continue,
            };
            if y >= c.y && y + 14 <= c.y + c.h && c.w >= 28 {
                let line = caption
                    .chars()
                    .skip(start)
                    .take((c.w - 16).unsigned_abs() as usize / 12)
                    .map(|ch| if ch.is_control() { ' ' } else { ch })
                    .collect();
                out.push(Paint::Text(c.x + 8, y, line, theme.ink));
            }
        }
        out
    }
}
