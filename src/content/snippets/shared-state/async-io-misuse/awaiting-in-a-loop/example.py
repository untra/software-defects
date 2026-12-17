# SMELL: awaiting inside the loop serializes the I/O
results = []
for uid in ids:
    results.append(await fetch_user(uid))   # one at a time

# RIGHT: schedule together, await once
results = await asyncio.gather(*(fetch_user(u) for u in ids))