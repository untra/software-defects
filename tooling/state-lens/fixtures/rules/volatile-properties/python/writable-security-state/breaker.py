TRUSTED = {"owner"}


def authorize(role):
    if role in TRUSTED:
        return True
    return False


def register(user, new_role):
    TRUSTED.add(new_role)
    return user
