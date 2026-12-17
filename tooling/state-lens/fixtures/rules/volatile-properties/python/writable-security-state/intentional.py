ADMIN_ROLES = ["owner"]


def can_delete(role):
    return role in ADMIN_ROLES


def grant_admin(actor_role, role):
    if actor_role in ADMIN_ROLES:
        ADMIN_ROLES.append(role)
