# SMELL: every concurrent miss recomputes the same hot key
def get(key):
    v = cache.get(key)
    if v is None:
        v = expensive(key)         # 1000 misses -> 1000 calls
        cache[key] = v
    return v

# RIGHT: single-flight -- one loader, the rest wait on it
def get(key):
    with inflight.lock(key):       # per-key lock
        v = cache.get(key)
        if v is None:
            v = expensive(key)
            cache[key] = v
        return v