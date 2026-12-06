# SMELL: check-then-act on shared state
if username not in users:        # two requests both see it free
    users[username] = create()   # both create -> duplicate user

# RIGHT: make the check-and-set one atomic step
with lock:                       # (or a DB unique constraint)
    if username not in users:
        users[username] = create()