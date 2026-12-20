use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt;
use std::rc::Rc;

use crate::object::Object;

pub type Env = Rc<RefCell<Environment>>;

pub struct Environment {
    store: HashMap<String, Object>,
    outer: Option<Env>,
}

impl Environment {
    pub fn get(&self, name: &str) -> Option<Object> {
        self.store
            .get(name)
            .cloned()
            .or_else(|| self.outer.as_ref()?.borrow().get(name))
    }

    pub fn set(&mut self, name: &str, value: Object) {
        self.store.insert(name.to_string(), value);
    }
}

// Not derived: a function stored in an environment captures that same
// environment (an `Rc` cycle), so a derived `Debug` would print the
// function, then its environment, then the function again, until the
// stack overflows. Printing only the variable names breaks the cycle.
impl fmt::Debug for Environment {
    fn fmt(&self, fmt: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt.debug_set().entries(self.store.keys()).finish()
    }
}

pub fn new_shared() -> Env {
    Rc::new(RefCell::new(Environment {
        store: HashMap::new(),
        outer: None,
    }))
}

pub fn new_enclosed(outer: Env) -> Env {
    Rc::new(RefCell::new(Environment {
        store: HashMap::new(),
        outer: Some(outer),
    }))
}
