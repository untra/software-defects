# SMELL: a /0 produces NaN that lands in a shared accumulator.
# (divide-by-zero x threading / mutexes)
import math
stats = {"sum": 0.0}
def record(latency, n):
    with lock:
        stats["sum"] += latency / n      # n == 0 -> NaN; NaN + x == NaN
# one bad sample (n == 0) makes stats["sum"] NaN forever; every reader of the
# shared aggregate now gets NaN -- the dashboard is permanently wrong.

# RIGHT: reject the non-finite value before it touches shared state.
def record(latency, n):
    if n == 0: return
    v = latency / n
    if not math.isfinite(v): return
    with lock:
        stats["sum"] += v