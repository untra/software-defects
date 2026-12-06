fn drop_done(queue: &mut Vec<String>) {
    queue.pop();
}

pub fn next_job(queue: &mut Vec<String>, cursor: usize) -> Option<String> {
    if cursor < queue.len() {
        drop_done(queue);
        return Some(queue[cursor].clone());
    }
    None
}
