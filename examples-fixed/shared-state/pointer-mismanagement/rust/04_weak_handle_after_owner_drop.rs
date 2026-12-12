use std::rc::Rc;

struct Job {
    payload: Rc<String>,
}

fn main() {
    let owner = Rc::new(String::from("invoice-42"));
    let job = Job {
        payload: Rc::clone(&owner),
    };
    drop(owner);
    println!("processed {}", job.payload);
}
