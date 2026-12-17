# SMELL: float math yields NaN/Infinity; a consumer assumes a finite number.
# (time / money / entropy x lack of input validation)
import math
rate = spent / hours          # hours == 0.0 -> inf;  0.0 / 0.0 -> nan
buckets[int(rate)] += 1       # int(inf) -> OverflowError; int(nan) -> ValueError
                              # first seen on a real row with hours == 0

# RIGHT: validate the numeric domain before you consume it.
if not math.isfinite(rate):
    raise ValueError("rate must be finite")
buckets[int(rate)] += 1