RECENT_ROLES = []


def update_profile(profile, requested_role):
    RECENT_ROLES.append(requested_role)
    profile["role"] = requested_role
    return profile
