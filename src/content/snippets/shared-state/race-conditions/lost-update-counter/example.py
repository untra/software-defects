import threading
counter = 0

def bump():
    global counter
    for _ in range(100_000):
        counter += 1           # read, +1, write -- not atomic

# Two threads race; final value is < 200000
t1, t2 = threading.Thread(target=bump), threading.Thread(target=bump)

# RIGHT: a lock makes the read-modify-write atomic
lock = threading.Lock()
def bump_safe():
    global counter
    for _ in range(100_000):
        with lock:
            counter += 1