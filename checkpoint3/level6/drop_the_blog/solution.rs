// Reference solution — copy into src/lib.rs.

use std::cell::{Cell, RefCell};

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Blog {
    pub drops: Cell<usize>,
    pub states: RefCell<Vec<bool>>,
}

impl Blog {
    pub fn new() -> Self {
        Blog {
            drops: Cell::new(0),
            states: RefCell::new(Vec::new()),
        }
    }

    pub fn new_article(&self, body: String) -> (usize, Article<'_>) {
        let id = self.new_id();
        (id, Article::new(id, body, self))
    }

    pub fn new_id(&self) -> usize {
        let mut states = self.states.borrow_mut();
        states.push(false);
        states.len() - 1
    }

    pub fn is_dropped(&self, id: usize) -> bool {
        self.states.borrow()[id]
    }

    pub fn add_drop(&self, id: usize) {
        self.drops.set(self.drops.get() + 1);
        self.states.borrow_mut()[id] = true;
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Article<'a> {
    id: usize,
    body: String,
    parent: &'a Blog,
}

impl<'a> Article<'a> {
    pub fn new(id: usize, body: String, parent: &'a Blog) -> Self {
        Article { id, body, parent }
    }

    pub fn discard(self) {
        if self.parent.is_dropped(self.id) {
            panic!("{} is already dropped", self.id);
        }
        self.parent.add_drop(self.id);
    }
}
