class Counter:
    def __init__(self):
        self.n = 0

    # SMELL: side effect on self, no return
    def bump(self):
        self.n += 1

# RIGHT: a value object that returns a new instance
from dataclasses import dataclass, replace

@dataclass(frozen=True)
class Counter:
    n: int = 0
    def bump(self):
        return replace(self, n=self.n + 1)