const ADMIN_ROLES = ["owner"];

function canDelete(role: string): boolean {
  return ADMIN_ROLES.includes(role);
}

function grantAdmin(actorRole: string, role: string): void {
  if (ADMIN_ROLES.includes(actorRole)) {
    ADMIN_ROLES.push(role);
  }
}

export { canDelete, grantAdmin };
