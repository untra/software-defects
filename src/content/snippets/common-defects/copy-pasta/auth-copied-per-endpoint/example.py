# SMELL: three endpoints, three hand-rolled auth checks
def view_a(req):
    if not req.user or req.user.role != "admin": return deny()
def view_b(req):
    if not req.user or req.user.role != "admin": return deny()

# RIGHT: extract the rule into a decorator
def admin_only(view):
    def wrapped(req):
        if not req.user or req.user.role != "admin":
            return deny()
        return view(req)
    return wrapped