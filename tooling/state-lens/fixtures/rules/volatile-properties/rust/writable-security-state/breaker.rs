use std::sync::Mutex as Lock;

static TRUSTED: Lock<Vec<String>> = Lock::new(Vec::new());

pub fn authorize(role: &str) -> bool {
    if TRUSTED.lock().unwrap().contains(&role.to_string()) {
        return true;
    }
    false
}

pub fn register(new_role: String) {
    TRUSTED.lock().unwrap().insert(0, new_role);
}
