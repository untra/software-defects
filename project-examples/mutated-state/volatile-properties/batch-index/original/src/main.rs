use std::panic;

fn drop_finished(batch: &mut Vec<String>) {
    batch.pop();
}

fn job_at(batch: &mut Vec<String>, cursor: usize) -> Option<String> {
    if cursor < batch.len() {
        drop_finished(batch);
        return Some(batch[cursor].clone());
    }
    None
}

fn main() {
    panic::set_hook(Box::new(|_| {}));
    let mut batch = vec!["build".to_string(), "test".to_string(), "deploy".to_string()];
    let job = panic::catch_unwind(panic::AssertUnwindSafe(|| job_at(&mut batch, 2)));
    match job {
        Ok(job) => println!("{}", job.unwrap_or_else(|| "none".to_string())),
        Err(_) => println!("stale index"),
    }
}
