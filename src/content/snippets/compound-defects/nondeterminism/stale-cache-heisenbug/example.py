# SMELL: cache a value that depends on hidden, mutable state.
# (cache-invalidation x impure-functions)
_cache = {}
def price(item):
    if item not in _cache:
        _cache[item] = item.base * TAX_RATE   # TAX_RATE: a mutable global
    return _cache[item]

TAX_RATE = 1.2     # later, far away, this changes -- the cache never hears

# RIGHT: make the function pure; key on every input.
def price(item, tax):
    return item.base * tax        # same inputs -> same output