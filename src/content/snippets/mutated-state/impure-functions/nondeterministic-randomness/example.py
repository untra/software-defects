import random

# IMPURE: nondeterministic, untestable
def roll():
    return random.randint(1, 6)

# PURE: inject the source of entropy
def roll(rng):
    return rng.randint(1, 6)

roll(random.Random(42))     # repeatable in tests