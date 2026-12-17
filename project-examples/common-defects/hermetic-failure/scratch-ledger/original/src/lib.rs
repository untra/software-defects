use std::fs;

pub fn record(entry: &str) -> usize {
    let path = std::env::temp_dir().join("ledger.txt");
    let mut entries = fs::read_to_string(&path).unwrap_or_default();
    entries.push_str(entry);
    entries.push('\n');
    fs::write(&path, &entries).unwrap();
    entries.lines().count()
}
