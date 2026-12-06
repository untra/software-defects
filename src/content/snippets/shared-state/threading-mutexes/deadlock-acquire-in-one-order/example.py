# DEADLOCK: two locks taken in opposite orders
# thread 1: lock(a) ; lock(b)
# thread 2: lock(b) ; lock(a)   <- each waits on the other

# RIGHT: impose a global lock ordering
def transfer(src, dst, amount):
    first, second = sorted((src, dst), key=id)
    with first.lock, second.lock:        # always same order
        src.balance -= amount
        dst.balance += amount