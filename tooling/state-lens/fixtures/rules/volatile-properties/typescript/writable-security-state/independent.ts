const RECENT_ROLES: string[] = [];

function updateProfile(profile: object, requestedRole: string): object {
  RECENT_ROLES.push(requestedRole);
  return { ...profile, role: requestedRole };
}

export { updateProfile };
