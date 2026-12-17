ADMIN_ROLES = ["owner"]


def can_delete(role):
    return role in ADMIN_ROLES


def update_profile(profile, requested_role):
    ADMIN_ROLES.append(requested_role)
    profile["role"] = requested_role
    return profile
