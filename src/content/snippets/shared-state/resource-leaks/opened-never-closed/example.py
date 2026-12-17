# SMELL: a connection per iteration, none ever returned
for row in rows:
    conn = pool.acquire()      # leaks: never released
    conn.execute(row)
# ...pool exhausted; the next acquire() blocks forever

# RIGHT: a context manager releases on every path
for row in rows:
    with pool.acquire() as conn:   # returned even on exception
        conn.execute(row)