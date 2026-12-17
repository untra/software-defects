use std::rc::Rc;
fn main() {
    let owner = Rc::new(1);
    let other = Rc::new(2);
    let weak = Rc::downgrade(&owner);
    drop(other);
    let _ = weak.upgrade();
}
