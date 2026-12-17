const RECENT_ROLES = [];

function updateProfile(profile, requestedRole) {
  RECENT_ROLES.push(requestedRole);
  return { ...profile, role: requestedRole };
}

module.exports = { updateProfile };
