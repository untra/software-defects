# WRONG: limit is an int, so it must be fine... right?
def paginate(items, limit):
    return items[:limit]          # limit=-1 silently drops the last row
                                  # limit=10**9 tries to slice everything

# RIGHT: constrain the range at the boundary
def paginate(items, limit):
    limit = max(1, min(int(limit), 100))
    return items[:limit]