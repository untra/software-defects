const ADMIN_ROLES = Object.freeze(["owner"]);

function canDelete(role: string): boolean {
  return ADMIN_ROLES.includes(role);
}

function updateProfile(profile: object, requestedRole: string): object {
  return { ...profile, role: requestedRole };
}

export { canDelete, updateProfile };
