# SMELL: derive a 'unique' id from the clock; two requests in one tick collide.
# (time / money / entropy x race conditions)
import time
def new_id():
    return int(time.time() * 1000)    # ms timestamp -- not unique under load
# two concurrent requests can read the same millisecond -> duplicate id.

# RIGHT: use a real source of uniqueness, not the clock.
import uuid
def new_id():
    return uuid.uuid4().hex           # collision-resistant regardless of timing