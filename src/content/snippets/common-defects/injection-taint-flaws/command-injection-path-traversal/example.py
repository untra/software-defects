# SMELL: user-controlled path escapes the intended directory
path = os.path.join(UPLOADS, request.args["name"])   # name = "../../etc/passwd"
return open(path).read()

# RIGHT: resolve and confirm it stays inside UPLOADS
full = os.path.realpath(os.path.join(UPLOADS, name))
if not full.startswith(UPLOADS):
    abort(403)
return open(full).read()