# SMELL: iterate a shared collection while another thread mutates it.
# (for-loop control flow x threading & mutexes)
for sid, s in sessions.items():      # another thread runs sessions.pop(...)
    if s.expired:
        reap(sid)                    # -> RuntimeError, or entries silently skipped

# RIGHT: iterate a snapshot; mutate the original under a lock.
for sid, s in list(sessions.items()):    # stable copy to walk
    if s.expired:
        with lock:
            sessions.pop(sid, None)