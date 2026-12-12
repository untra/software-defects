# SMELL: cents truncated to int before adding to a shared ledger.
# (type errors x threading & mutexes)
with lock:
    ledger["cents"] += int(amount)     # amount=10.99 -> 10; 0.99 lost every add
# the lock serializes the write, but the truncation is already baked in;
# the shared total drifts low and can never be reconciled.

# RIGHT: keep an exact integer-cents type end to end; never coerce lossily.
cents = round(Decimal(amount) * 100)   # exact, total-preserving
with lock:
    ledger["cents"] += cents