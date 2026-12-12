# SMELL: blind retry of a non-idempotent call -> double charge
for _ in range(3):
    try:
        return charge(card, amount)   # a timeout is not a failure!
    except Timeout:
        continue                       # the first call may have won

# RIGHT: an idempotency key makes retries safe to repeat
key = idempotency_key(order)
for _ in range(3):
    try:
        return charge(card, amount, idempotency_key=key)
    except Timeout:
        continue        # the server dedupes by key -> at most one charge