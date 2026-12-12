use std::collections::HashMap;
fn preview(positions: &mut HashMap<&str, usize>, name: &'static str) -> usize {
    let position = positions.entry(name).or_default();
    *position += 1;
    *position
}
fn main() {
    let name = "tag";
    let mut positions: HashMap<&str, usize> = HashMap::new();
    let first = preview(&mut positions, name);
    let second = preview(&mut positions, name);
    println!("{} {} {}", first, second, positions.get(name).unwrap_or(&0));
}
