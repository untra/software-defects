use std::time::SystemTime;

pub fn expired(deadline: SystemTime) -> bool {
    SystemTime::now() >= deadline
}
