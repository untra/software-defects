// STATEFUL TOOL: a `mut` counter advanced by hand
let mut i = 0;
while i <= v.len() {          // <= goes one past the end
    println!("{}", v[i]);     // panics: index out of bounds
    i += 1;
}

// RIGHT: iterate; the bound is not yours to manage
for x in &v { println!("{}", x); }