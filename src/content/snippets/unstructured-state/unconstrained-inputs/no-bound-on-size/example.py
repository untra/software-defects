# WRONG: read the whole upload into memory
data = request.body.read()           # a 10GB POST is now 10GB of RAM

# RIGHT: enforce a limit before you ever allocate
MAX = 5 * 1024 * 1024
data = request.body.read(MAX + 1)
if len(data) > MAX:
    raise ValueError("payload too large")