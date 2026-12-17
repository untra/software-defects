use std::collections::HashMap;
fn preview(position: usize) -> usize {
    position + 1
}
fn main() {
    let name = "tag";
    let mut positions: HashMap<&str, usize> = HashMap::new();
    let first = preview(*positions.get(name).unwrap_or(&0));
    let second = preview(*positions.get(name).unwrap_or(&0));
    println!("{} {} {}", first, second, positions.get(name).unwrap_or(&0));
    positions.insert(name, second);
    println!("consumed {}", positions[name]);
}
