pub fn next_job(queue: &mut Vec<String>, cursor: usize) -> Option<String> {
    if cursor < queue.len() {
        queue.sort();
        return Some(queue[cursor].clone());
    }
    None
}
