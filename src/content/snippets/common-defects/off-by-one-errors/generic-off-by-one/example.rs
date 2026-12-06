// WRONG: 0..=n is inclusive -> indexes v.len()
for i in 0..=v.len() {
    println!("{}", v[i]);   // panics on the last i
}

// RIGHT: 0..n is half-open (or just iterate)
for x in &v { println!("{}", x); }