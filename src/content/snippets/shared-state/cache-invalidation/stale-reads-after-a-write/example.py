cache = {}

# SMELL: cache forever, never invalidate -> stale reads
def get_user(uid):
    if uid not in cache:
        cache[uid] = db.fetch(uid)
    return cache[uid]               # update in db? caller never sees it

# RIGHT: invalidate on write; treat it as part of the work order
def update_user(uid, data):
    db.write(uid, data)
    cache.pop(uid, None)            # the recall happens now