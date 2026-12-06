# SMELL: read-modify-write on shared state with no lock.
# (threading-mutexes x increment / decrement)
balance = 0
def deposit():
    global balance
    balance = balance + 1          # read, +1, write -- not atomic

# 1000 threads each deposit() -> balance is often < 1000:
# updates interleave and clobber one another.

# RIGHT: serialize the critical section.
lock = Lock()
def deposit():
    global balance
    with lock:
        balance += 1