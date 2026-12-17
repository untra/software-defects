# CLASSIC TRAP: the default list is created once and shared
def append(item, bucket=[]):
    bucket.append(item)
    return bucket

append(1)   # [1]
append(2)   # [1, 2]  <-- not what anyone expects

# RIGHT: sentinel default, fresh value each call
def append(item, bucket=None):
    bucket = [] if bucket is None else bucket
    bucket.append(item)
    return bucket