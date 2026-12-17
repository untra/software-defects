def _order(entries):
    entries.reverse()


def newest(entries):
    _order(entries)
    return entries[0]


def summary(log):
    latest = newest(log)
    return f"{latest} of {len(log)}, oldest {log[0]}"
