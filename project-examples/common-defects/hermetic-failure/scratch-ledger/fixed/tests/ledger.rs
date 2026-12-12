use std::fs;
use std::path::Path;

fn main() {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join("ledger");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).unwrap();
    println!("{}", ledger::record(&directory, "deposit"));
}
