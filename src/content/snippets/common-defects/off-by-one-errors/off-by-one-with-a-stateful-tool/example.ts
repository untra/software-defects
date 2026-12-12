// STATEFUL TOOL: a mutable cursor advanced by hand
let cursor = 0;
const out: string[] = [];
while (cursor <= items.length) {   // <= overshoots by one
  out.push(items[cursor]);         // last push is items[length] -> undefined
  cursor += 1;
}

// RIGHT: let the language own the bound
const out = items.map((x) => x);