use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
fn main() {
    let mut m = HashMap::new();
    m.insert("k", Rc::new(RefCell::new(1)));
    let mut h = Rc::clone(m.get("k").unwrap());
    m.insert("k", Rc::new(RefCell::new(2)));
    h = Rc::clone(m.get("k").unwrap());
    *h.borrow_mut() = 3;
}
