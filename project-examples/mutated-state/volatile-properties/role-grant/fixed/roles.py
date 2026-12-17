ADMIN_ROLES = ["owner"]


def can_delete(role):
    return role in ADMIN_ROLES
