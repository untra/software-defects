# SMELL: check-then-use -- the file can change in the gap (TOCTOU)
if os.path.exists(path):          # an attacker swaps the file here...
    with open(path) as f:          # ...so you open something else
        return f.read()

# RIGHT: just try to open it; let one syscall decide atomically
try:
    with open(path) as f:
        return f.read()
except FileNotFoundError:
    return None