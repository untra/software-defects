class Timer:
    def __init__(self): self.count = 0
    def tick(self): self.count += 1

t = Timer()

# A *bound* method keeps its self -- this is safe in Python
schedule(t.tick)            # fine: t.tick is bound to t

# SMELL: the *unbound* function needs self passed in
schedule(Timer.tick)        # TypeError: missing 'self'