// Rust makes mutation opt-in and visible.
let x = 5;
// x = 6;          // compile error: cannot assign twice

let mut y = 5;     // `mut` is a loud, searchable marker
y = 6;             // allowed -- and obvious in review

// Prefer shadowing to transform without mutating:
let total = 5;
let total = total + 1;   // new binding, old one untouched