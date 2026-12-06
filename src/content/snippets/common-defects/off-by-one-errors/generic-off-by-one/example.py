items = [1, 2, 3, 4, 5]

# WRONG: range() is already exclusive of the end
for i in range(len(items) - 1):
    process(items[i])

# RIGHT: iterate the object, not an index
for item in items:
    process(item)