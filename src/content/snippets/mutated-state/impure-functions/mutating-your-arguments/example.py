# SMELL: the helper mutates the list it was handed
def normalize(items):
    items.sort()
    return items

data = [3, 1, 2]
normalize(data)
data            # [1, 2, 3]  <-- surprise side effect

# RIGHT: return a new, sorted list
def normalize(items):
    return sorted(items)