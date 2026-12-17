// SMELL: awaiting in a loop runs requests one at a time
const out = [];
for (const id of ids) {
  out.push(await fetchUser(id));   // N round-trips, strictly serial
}

// RIGHT: start them together, await as a batch
const out = await Promise.all(ids.map(fetchUser));