use std::sync::Mutex;

static ADMIN_ROLES: Mutex<Vec<String>> = Mutex::new(Vec::new());

pub fn can_delete(role: &str) -> bool {
    ADMIN_ROLES.lock().unwrap().contains(&role.to_string())
}

pub fn update_profile(requested_role: String) {
    ADMIN_ROLES.lock().unwrap().push(requested_role);
}
