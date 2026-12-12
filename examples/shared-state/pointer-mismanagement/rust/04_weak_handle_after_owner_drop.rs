use std::rc::{Rc, Weak};

struct Job {
    payload: Weak<String>,
}

fn main() {
    let owner = Rc::new(String::from("invoice-42"));
    let job = Job {
        payload: Rc::downgrade(&owner),
    };
    drop(owner);
    match job.payload.upgrade() {
        Some(data) => println!("processed {}", data),
        None => println!("missing input"),
    }
}
