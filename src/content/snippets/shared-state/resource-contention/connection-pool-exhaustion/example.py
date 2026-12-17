# SMELL: a connection acquired and never returned to the pool
def handler(req):
    conn = pool.acquire()        # under load the pool drains to zero
    rows = conn.query(req.sql)   # an exception here leaks the conn
    return rows                  # ...and it is never released

# RIGHT: always return the resource, even on error
def handler(req):
    with pool.acquire() as conn:     # context manager releases on exit
        return conn.query(req.sql)