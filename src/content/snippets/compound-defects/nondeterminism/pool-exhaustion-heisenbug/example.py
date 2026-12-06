# SMELL: a short pool + a per-call timeout -> success depends on live load.
# (resource contention x time/money/entropy)
pool = ConnectionPool(size=4)
def handler(req):
    conn = pool.acquire(timeout=0.2)   # under load: sometimes returns None
    return conn.query(req.sql)         # ...then AttributeError, only sometimes

# RIGHT: size for peak, fail explicitly, never act on a missed acquire.
def handler(req):
    conn = pool.acquire(timeout=2.0)
    if conn is None:
        raise ServiceBusy()            # deterministic, observable backpressure
    try:
        return conn.query(req.sql)
    finally:
        pool.release(conn)