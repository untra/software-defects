use std::sync::Mutex;

static ADMIN_ROLES: Mutex<Vec<String>> = Mutex::new(Vec::new());

pub fn can_delete(role: &str) -> bool {
    ADMIN_ROLES.lock().unwrap().contains(&role.to_string())
}

pub fn grant_admin(actor_role: &str, role: String) {
    if ADMIN_ROLES.lock().unwrap().contains(&actor_role.to_string()) {
        ADMIN_ROLES.lock().unwrap().push(role);
    }
}
