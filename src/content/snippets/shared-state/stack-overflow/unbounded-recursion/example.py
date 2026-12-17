# SMELL: no base case reached (e.g. a cyclic list)
def depth(node):
    return 1 + depth(node.next)   # recurses forever

# RIGHT: iterate -- constant stack, any length
def depth(node):
    n = 0
    while node is not None:
        n += 1
        node = node.next
    return n