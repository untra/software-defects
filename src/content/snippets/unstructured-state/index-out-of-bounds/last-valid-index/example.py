items = ["a", "b", "c"]

def lookup(index, accepts):
    if accepts(index, len(items)):
        return items[index]
    return "rejected"

for index in (2, 3):
    try:
        faulty = lookup(index, lambda i, size: 0 <= i <= size)
    except IndexError:
        faulty = "IndexError"
    fixed = lookup(index, lambda i, size: 0 <= i < size)
    print(index, faulty, fixed)
