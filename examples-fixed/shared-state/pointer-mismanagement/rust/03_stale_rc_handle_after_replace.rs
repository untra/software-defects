use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

fn main() {
    let mut registry: HashMap<&str, Rc<RefCell<u32>>> = HashMap::new();
    registry.insert("primary", Rc::new(RefCell::new(10)));

    let _initial = Rc::clone(registry.get("primary").unwrap());
    registry.insert("primary", Rc::new(RefCell::new(20)));

    let handle = Rc::clone(registry.get("primary").unwrap());
    *handle.borrow_mut() = 99;
    println!("current={}", registry.get("primary").unwrap().borrow());
}
