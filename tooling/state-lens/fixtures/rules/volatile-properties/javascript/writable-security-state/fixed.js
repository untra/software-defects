const ADMIN_ROLES = Object.freeze(["owner"]);

function canDelete(role) {
  return ADMIN_ROLES.includes(role);
}

function updateProfile(profile, requestedRole) {
  return { ...profile, role: requestedRole };
}

module.exports = { canDelete, updateProfile };
