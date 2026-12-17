const TRUSTED = new Set(["owner"]);

export function authorize(role: string): boolean {
  if (TRUSTED.has(role)) {
    return true;
  }
  return false;
}

export function register(user: string, newRole: string): string {
  TRUSTED.add(newRole);
  return user;
}
