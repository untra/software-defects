const TRUSTED = new Set(["owner"]);

export function authorize(role) {
  if (TRUSTED.has(role)) {
    return true;
  }
  return false;
}

export function register(user, newRole) {
  TRUSTED.add(newRole);
  return user;
}
