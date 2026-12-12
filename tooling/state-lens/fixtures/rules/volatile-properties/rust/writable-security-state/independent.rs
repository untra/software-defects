use std::sync::Mutex;

static RECENT_ROLES: Mutex<Vec<String>> = Mutex::new(Vec::new());

pub fn update_profile(requested_role: String) {
    RECENT_ROLES.lock().unwrap().push(requested_role);
}
