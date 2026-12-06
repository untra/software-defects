# SMELL: a pooled context handed out without clearing the last user
ctx = pool.acquire()             # still holds the previous request's user
ctx.run(request)                 # ...so this request acts as the wrong user
pool.release(ctx)

# RIGHT: reset the per-actor state on borrow, so nothing crosses over
ctx = pool.acquire()
ctx.reset()                      # wipe identity before reuse
ctx.user = request.user
ctx.run(request)
pool.release(ctx)