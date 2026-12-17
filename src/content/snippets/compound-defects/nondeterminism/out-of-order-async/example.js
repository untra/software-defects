// SMELL: two requests write one variable; last to resolve wins, not last asked.
// (var/let/mut x async I/O misuse)
let results;
async function search(q) {
  results = await fetchJSON(q);   // a slow early query can land AFTER a fast late one
  render(results);                // -> stale results overwrite the fresh ones
}

// RIGHT: tie the write to the latest request; drop out-of-order completions.
let latest = 0;
async function search(q) {
  const seq = ++latest;
  const r = await fetchJSON(q);
  if (seq === latest) render(r);  // ignore anything but the newest query