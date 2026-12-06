pub fn next_job(queue: &mut Vec<String>, cursor: usize) -> String {
    queue.pop();
    queue[cursor].clone()
}
