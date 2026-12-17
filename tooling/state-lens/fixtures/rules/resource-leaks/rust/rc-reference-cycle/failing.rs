use std::cell::RefCell;
use std::rc::Rc;

struct Node {
    peer: RefCell<Option<Rc<Node>>>,
}

fn open_session() {
    let client = Rc::new(Node { peer: RefCell::new(None) });
    let server = Rc::new(Node { peer: RefCell::new(None) });
    *client.peer.borrow_mut() = Some(Rc::clone(&server));
    *server.peer.borrow_mut() = Some(Rc::clone(&client));
}
