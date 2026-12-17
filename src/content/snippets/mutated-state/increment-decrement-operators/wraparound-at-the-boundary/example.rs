// Rust makes the choice explicit instead of guessing.
let x: u8 = 255;
// let y = x + 1;        // debug: panics; release: wraps to 0

// Spell out which behavior you actually want:
let wrapped = x.wrapping_add(1);     // 0, on purpose
let checked = x.checked_add(1);      // None -> you must handle it
let (v, of) = x.overflowing_add(1);  // (0, true) -- carry flag

match checked {
    Some(n) => println!("{n}"),
    None    => eprintln!("would overflow"),
}