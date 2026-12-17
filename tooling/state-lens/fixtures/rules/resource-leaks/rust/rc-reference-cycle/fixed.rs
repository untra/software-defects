use std::cell::RefCell;
use std::rc::{Rc, Weak};

struct Node {
    peer: RefCell<Option<Weak<Node>>>,
}

fn open_session() {
    let client = Rc::new(Node { peer: RefCell::new(None) });
    let server = Rc::new(Node { peer: RefCell::new(None) });
    *client.peer.borrow_mut() = Some(Rc::downgrade(&server));
    *server.peer.borrow_mut() = Some(Rc::downgrade(&client));
}
