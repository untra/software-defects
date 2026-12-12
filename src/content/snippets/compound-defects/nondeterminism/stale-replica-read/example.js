// SMELL: write to primary, immediately read from an async replica.
// (var/let/mut x async I/O misuse)
await primary.set(userId, profile);          // write
let current = await replica.get(userId);     // replica lags -> stale read
render(current);                             // acts on a value that moved

// RIGHT: read-your-writes -- read from primary (or wait for the version).
await primary.set(userId, profile);
let current = await primary.get(userId);     // or replica.waitFor(version)
render(current);