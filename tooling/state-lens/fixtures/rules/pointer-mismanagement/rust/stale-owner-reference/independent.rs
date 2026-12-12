use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
fn main() {
    let mut m = HashMap::new();
    m.insert("a", Rc::new(RefCell::new(1)));
    let h = Rc::clone(m.get("a").unwrap());
    m.insert("b", Rc::new(RefCell::new(2)));
    *h.borrow_mut() = 3;
}
