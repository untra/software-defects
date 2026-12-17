# SMELL: O(n^2) over an input whose size nobody bounded.
# (for-loop control flow x unconstrained inputs)
seen = []
for item in payload:            # payload size is caller-controlled
    if item not in seen:        # 'in' on a list is O(n) each pass
        seen.append(item)       # whole loop is O(n^2): 100k items -> 10^10 ops
# fine on the dev's 50-row sample; the request times out / OOMs in prod.

# RIGHT: bound the input, and pick the right data structure.
if len(payload) > MAX_ITEMS:
    raise ValueError("payload too large")
seen = set(payload)             # O(n) de-dup, memory capped