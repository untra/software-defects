# SMELL: predictable name + check-then-open lets a symlink slip in.
# (file/network access x time/money/entropy)
import os, time
path = f"/tmp/job-{int(time.time())}.tmp"   # predictable, guessable name
if not os.path.exists(path):                # time-of-check
    with open(path, "w") as f:              # time-of-use -- another process
        f.write(secret)                     # may have planted a symlink here

# RIGHT: unpredictable name + atomic, no-follow create owns the check.
import tempfile
fd, path = tempfile.mkstemp()               # O_EXCL|O_CREAT, random name
with os.fdopen(fd, "w") as f:               # no check/use gap, no symlink
    f.write(secret)