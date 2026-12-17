# Mixed types compare and concatenate unpredictably
"3" * 3          # '333', not 9
sorted([1, "2", 3])   # TypeError at runtime, deep in a loop

# RIGHT: type hints + a runtime guard at the edge
def area(w: float, h: float) -> float:
    w, h = float(w), float(h)     # coerce once, deliberately
    return w * h