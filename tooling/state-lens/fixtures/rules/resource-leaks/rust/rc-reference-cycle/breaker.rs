use std::cell::RefCell;
use std::rc::Rc;

struct Node {
    peer: RefCell<Option<Rc<Node>>>,
}

fn three_node_cycle() {
    let a = Rc::new(Node { peer: RefCell::new(None) });
    let b = Rc::new(Node { peer: RefCell::new(None) });
    let c = Rc::new(Node { peer: RefCell::new(None) });
    *a.peer.borrow_mut() = Some(Rc::clone(&b));
    *b.peer.borrow_mut() = Some(Rc::clone(&c));
    *c.peer.borrow_mut() = Some(Rc::clone(&a));
}
