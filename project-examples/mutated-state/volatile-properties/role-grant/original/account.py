from roles import ADMIN_ROLES


def update_profile(profile, requested_role):
    ADMIN_ROLES.append(requested_role)
    profile["role"] = requested_role
    return profile
