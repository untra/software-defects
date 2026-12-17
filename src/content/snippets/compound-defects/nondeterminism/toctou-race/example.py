# SMELL: check and use are two steps; state can change between them.
# (race-conditions x improper-initialization)
import os
if not os.path.exists(path):      # time-of-check
    os.makedirs(path)             # time-of-use -- another thread or process
                                  # may have created it in the gap -> crash

# RIGHT: act atomically; let the operation own the check.
os.makedirs(path, exist_ok=True)  # no window between check and use