// WRONG: <= on a half-open length reads one past the end
let total = 0;
for (let i = 0; i <= xs.length; i++) total += xs[i];  // xs[length] is undefined

// RIGHT: strict <, or reduce and never index at all
const total = xs.reduce((a, b) => a + b, 0);