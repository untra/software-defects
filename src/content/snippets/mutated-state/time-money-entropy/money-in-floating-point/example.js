// SMELL: dollars as floats
0.1 + 0.2;                 // 0.30000000000000004
(0.1 + 0.2).toFixed(2);    // "0.30"  -- hides, doesn't fix

// RIGHT: work in integer cents, format only at the edge
const cents = (a, b) => a + b;     // 10 + 20 -> 30
const fmt = (c) => `$${(c / 100).toFixed(2)}`;