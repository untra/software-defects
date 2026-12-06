fn drop_done(queue: &mut Vec<String>) {
    queue.pop();
}

pub fn next_job(queue: &mut Vec<String>, cursor: usize) -> Option<String> {
    drop_done(queue);
    if cursor < queue.len() {
        return Some(queue[cursor].clone());
    }
    None
}
