# SMELL: a cache key built from set iteration order (randomized per process).
# (impure functions x cache invalidation)
def cache_key(tags):
    return ",".join(str(t) for t in set(tags))   # set order varies per process
cache[cache_key(tags)] = render(tags)            # key differs across workers
# -> each worker writes/reads a different key; the shared cache never hits.

# RIGHT: impose a stable order so the key is a pure function of the inputs.
def cache_key(tags):
    return ",".join(sorted(set(map(str, tags))))  # deterministic across runs