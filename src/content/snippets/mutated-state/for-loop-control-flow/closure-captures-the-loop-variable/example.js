// SMELL: var shares ONE binding across the whole loop
const fns = [];
for (var i = 0; i < 3; i++) {
  fns.push(() => i);
}
fns.map(f => f());   // [3, 3, 3]

// RIGHT: let gives each iteration its own binding
for (let i = 0; i < 3; i++) {
  fns.push(() => i);
}
fns.map(f => f());   // [0, 1, 2]