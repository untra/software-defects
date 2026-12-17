# SMELL: a shared mutable default accumulates state across calls.
# (aliasing mutable defaults x type errors)
def collect(item, into=[]):     # one list, shared by every call
    into.append(item)
    return sum(into)            # crashes once a non-number slips in

collect(1); collect(2)          # fine
collect("x")                    # TypeError on the NEXT caller's sum(into)

# RIGHT: a fresh container per call; the type stays local and predictable.
def collect(item, into=None):
    into = [] if into is None else into
    into.append(item)
    return sum(into)