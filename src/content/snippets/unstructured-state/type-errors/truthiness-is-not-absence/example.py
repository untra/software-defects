def page_size(n):
    return n or 50        # BUG: page_size(0) -> 50

# RIGHT: be explicit about None vs a falsy-but-valid value
def page_size(n):
    return 50 if n is None else n