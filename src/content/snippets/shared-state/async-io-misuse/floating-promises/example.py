import asyncio

# SMELL: task created but never awaited -> may be GC'd mid-flight
async def main():
    asyncio.create_task(save(x))   # warning: never awaited
    return

# RIGHT: gather and await, propagate exceptions
async def main():
    await asyncio.gather(*(save(i) for i in items))