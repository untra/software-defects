// SMELL: var is hoisted and function-scoped
function lookup(list) {
  for (var i = 0; i < list.length; i++) {
    if (list[i] === null) break;
  }
  return i;          // <-- i still visible here; leaks the loop counter
}

// RIGHT: let is block-scoped; the name cannot escape
function lookup(list) {
  let found = -1;
  for (let i = 0; i < list.length; i++) {
    if (list[i] === null) { found = i; break; }
  }
  return found;
}