# BUG: the loop may finish without returning -> implicit None
def find_admin(users):
    for u in users:
        if u.role == "admin":
            return u
    # no admin? falls off the end -> None

admin = find_admin(users)
admin.notify()        # AttributeError: 'NoneType' has no 'notify'

# RIGHT: make the 'not found' case explicit
def find_admin(users):
    return next((u for u in users if u.role == "admin"), None)