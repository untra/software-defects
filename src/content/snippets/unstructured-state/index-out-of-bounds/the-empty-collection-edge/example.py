def latest(events):
    return events[-1]              # IndexError on []

# RIGHT: handle empty, or use a safe accessor
def latest(events):
    return events[-1] if events else None