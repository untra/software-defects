pub fn next_job(queue: &mut Vec<String>, cursor: usize) -> String {
    if cursor >= queue.len() {
        return String::new();
    }
    queue.truncate(cursor);
    queue[cursor].clone()
}
