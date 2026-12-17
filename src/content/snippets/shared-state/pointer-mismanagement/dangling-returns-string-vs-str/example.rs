// Returning a reference to a local would dangle.
// Rust rejects it at compile time.
fn greeting() -> &str {        // error: missing lifetime; borrows a local
    let s = String::from("hi");
    &s                          // `s` is dropped at end of scope
}

// RIGHT: hand back ownership, not a borrow
fn greeting() -> String { String::from("hi") }