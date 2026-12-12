// Integer divide by zero PANICS; float gives inf/NaN.
// Rust pushes you to encode the failure in the type.
fn current(v: f64, r: f64) -> Result<f64, &'static str> {
    if r == 0.0 { return Err("resistance is zero"); }
    Ok(v / r)
}

match current(5.0, 0.0) {
    Ok(i)  => println!("{i} A"),
    Err(e) => eprintln!("rejected: {e}"),
}