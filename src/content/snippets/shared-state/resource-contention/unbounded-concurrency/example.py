import asyncio

# SMELL: launch every task at once -> thousands of open sockets
await asyncio.gather(*(fetch(u) for u in urls))   # all 50k at once

# RIGHT: a semaphore bounds how many run concurrently
sem = asyncio.Semaphore(20)
async def bounded(u):
    async with sem:
        return await fetch(u)
await asyncio.gather(*(bounded(u) for u in urls))