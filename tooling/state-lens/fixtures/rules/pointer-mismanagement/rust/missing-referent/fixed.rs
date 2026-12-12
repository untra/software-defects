use std::rc::Rc;
fn main() {
    let owner = Rc::new(1);
    let strong = Rc::clone(&owner);
    drop(owner);
    let _ = *strong;
}
