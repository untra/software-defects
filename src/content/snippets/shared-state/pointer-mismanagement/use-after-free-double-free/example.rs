// Ownership makes use-after-free a compile error.
let s = String::from("hello");
let moved = s;            // ownership moves out of `s`
// println!("{s}");       // error: borrow of moved value `s`

// Borrowing rules also separate owned String from borrowed &str
fn len(text: &str) -> usize { text.len() }   // borrows, never frees