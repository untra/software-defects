const ADMIN_ROLES = ["owner"];

function canDelete(role) {
  return ADMIN_ROLES.includes(role);
}

function grantAdmin(actorRole, role) {
  if (ADMIN_ROLES.includes(actorRole)) {
    ADMIN_ROLES.push(role);
  }
}

module.exports = { canDelete, grantAdmin };
