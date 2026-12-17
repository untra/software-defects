use std::cell::RefCell;
use std::rc::Rc;

struct Node {
    peer: RefCell<Option<Rc<Node>>>,
}

fn link_one_way() {
    let parent = Rc::new(Node { peer: RefCell::new(None) });
    let child = Rc::new(Node { peer: RefCell::new(None) });
    *parent.peer.borrow_mut() = Some(Rc::clone(&child));
}
