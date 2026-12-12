use std::rc::Rc;
fn main() {
    let owner = Rc::new(1);
    let weak = Rc::downgrade(&owner);
    drop(owner);
    let _ = weak.upgrade();
}
