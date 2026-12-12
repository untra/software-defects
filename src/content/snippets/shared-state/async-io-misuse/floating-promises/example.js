// SMELL: floating promise -- errors vanish, order is undefined
items.forEach(async (i) => { await save(i); });  // not awaited
doNext();   // runs before any save() finishes

// RIGHT: await the whole batch, surface failures
const results = await Promise.allSettled(items.map(save));
const failed = results.filter(r => r.status === "rejected");
if (failed.length) throw new AggregateError(failed, "some saves failed");