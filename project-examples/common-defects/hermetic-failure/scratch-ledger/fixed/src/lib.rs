use std::fs;
use std::path::Path;

pub fn record(directory: &Path, entry: &str) -> usize {
    let path = directory.join("ledger.txt");
    let mut entries = fs::read_to_string(&path).unwrap_or_default();
    entries.push_str(entry);
    entries.push('\n');
    fs::write(&path, &entries).unwrap();
    entries.lines().count()
}
