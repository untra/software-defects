# SMELL: handlers self-register at import; last writer wins, order undefined.
# (macro & mixin misuse x async I/O misuse)
HANDLERS = {}
def route(path):
    def deco(fn):
        HANDLERS[path] = fn      # silently overwrites any prior handler
        return fn
    return deco
# two plugins both @route('/pay'); whichever module imports last wins,
# and lazy/async import makes that order nondeterministic.

# RIGHT: register explicitly with a priority; reject silent duplicates.
def register(path, fn, priority):
    cur = HANDLERS.get(path)
    if cur and cur.priority >= priority:
        return
    HANDLERS[path] = Handler(fn, priority)   # deterministic resolution