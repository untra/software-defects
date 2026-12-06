use std::time::SystemTime;

pub fn expired(deadline: SystemTime, now: SystemTime) -> bool {
    now >= deadline
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, UNIX_EPOCH};

    #[test]
    fn future_deadline_is_open() {
        let deadline = UNIX_EPOCH + Duration::from_secs(1_900_000_000);
        assert!(!expired(deadline, deadline - Duration::from_secs(1)));
    }
}
