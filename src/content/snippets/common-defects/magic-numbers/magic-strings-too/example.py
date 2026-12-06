# SMELL: bare strings are magic numbers in disguise
if user.role == "admin":          # typo "Admin" silently denies
    grant()

# RIGHT: a named enum the type checker can police
class Role(str, Enum):
    ADMIN = "admin"

if user.role == Role.ADMIN:
    grant()