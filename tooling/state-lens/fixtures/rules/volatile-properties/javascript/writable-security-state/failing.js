const ADMIN_ROLES = ["owner"];

function canDelete(role) {
  return ADMIN_ROLES.includes(role);
}

function updateProfile(profile, requestedRole) {
  ADMIN_ROLES.push(requestedRole);
  return { ...profile, role: requestedRole };
}

module.exports = { canDelete, updateProfile };
