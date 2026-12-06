# SMELL: a pooled connection carries un-reset state from a prior user.
# (impure-functions x resource-leaks)
conn = pool.acquire()
# the previous borrower left a transaction open / a session var set
rows = conn.execute("SELECT * FROM report")   # sees the leftover state
pool.release(conn)                            # returned dirty, never reset
# whether you get clean or dirty results depends on who held conn before you.

# RIGHT: reset on borrow and return; never trust pooled state.
conn = pool.acquire()
try:
    conn.rollback()                # a known-clean starting state
    rows = conn.execute("SELECT * FROM report")
finally:
    conn.rollback(); pool.release(conn)