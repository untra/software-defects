cache = {"price": (25, 10)}

def lookup(key, now, is_fresh):
    value, expires_at = cache[key]
    return value if is_fresh(now, expires_at) else "miss"

for tick in (9, 10, 11):
    faulty = lookup("price", tick, lambda now, expiry: now <= expiry)
    fixed = lookup("price", tick, lambda now, expiry: now < expiry)
    print(tick, faulty, fixed)
