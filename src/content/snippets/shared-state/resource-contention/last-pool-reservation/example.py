from threading import Lock

CAPACITY = 3

class Pool:
    def __init__(self, has_room):
        self.in_use = 0
        self.lock = Lock()
        self.has_room = has_room

    def reserve(self):
        with self.lock:
            if self.has_room(self.in_use, CAPACITY):
                self.in_use += 1
                return True
            return False

faulty = Pool(lambda used, capacity: used <= capacity)
fixed = Pool(lambda used, capacity: used < capacity)
for request in range(1, CAPACITY + 2):
    print(request, faulty.reserve(), fixed.reserve())
