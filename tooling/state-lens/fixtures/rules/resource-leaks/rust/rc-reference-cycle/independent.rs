use std::rc::Rc;

fn standalone() {
    let a = Rc::new(1);
    let _b = Rc::clone(&a);
}
