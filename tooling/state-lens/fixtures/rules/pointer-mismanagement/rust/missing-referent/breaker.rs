use std::rc::Rc;
fn main() {
    let owner = Rc::new(1);
    let keep = Rc::clone(&owner);
    let weak = Rc::downgrade(&owner);
    drop(owner);
    let _ = (keep, weak.upgrade());
}
