# SMELL: a list assumed to be all numbers; one path appends a string.
# (this-mutation x duck typing without contracts)
def total(items):
    return sum(x * 2 for x in items)    # assumes every x is numeric

items.append(row["qty"])                # row["qty"] is "3" from a CSV -> str
total(items)                            # TypeError on the one string element

# RIGHT: validate the element's type at the boundary; coerce or reject.
def add_qty(items, raw):
    try:
        items.append(int(raw))          # parse into the expected type
    except (TypeError, ValueError):
        raise BadRow(f"qty not an int: {raw!r}")