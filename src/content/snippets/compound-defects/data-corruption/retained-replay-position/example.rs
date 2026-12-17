use std::collections::HashMap;
fn advance(positions: &mut HashMap<&str, usize>, name: &'static str) -> usize {
    let position = positions.entry(name).or_default();
    *position += 1;
    *position
}

#[derive(Default)]
struct Run {
    positions: HashMap<&'static str, usize>,
    applied: HashMap<&'static str, usize>,
    values: Vec<&'static str>,
}
impl Run {
    fn parse(&mut self, args: &[&'static str]) {
        let positions = &mut self.positions;
        for arg in args {
            let (name, value) = arg.split_once('=').unwrap();
            let ordinal = advance(positions, name);
            let applied = self.applied.entry(name).or_default();
            if ordinal > *applied {
                self.values.push(value);
                *applied = ordinal;
            }
        }
    }
}
fn main() {
    let mut run = Run::default();
    run.parse(&["--tag=a", "--tag=b"]);
    run.parse(&["--tag=a", "--tag=b", "--tag=c"]);
    println!("{}", run.values.join(","));
}
