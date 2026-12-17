# SMELL: a module-level slot reused by every concurrent request
_current_user = None
def set_user(u):
    global _current_user
    _current_user = u
def audit(action):
    log(_current_user, action)   # another request may have overwritten it

# RIGHT: carry per-request state with the request, not in a global
def audit(user, action):
    log(user, action)            # state travels with the caller