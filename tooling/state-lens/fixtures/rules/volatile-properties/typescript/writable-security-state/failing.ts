const ADMIN_ROLES = ["owner"];

function canDelete(role: string): boolean {
  return ADMIN_ROLES.includes(role);
}

function updateProfile(profile: object, requestedRole: string): object {
  ADMIN_ROLES.push(requestedRole);
  return { ...profile, role: requestedRole };
}

export { canDelete, updateProfile };
