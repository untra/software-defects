// Coercion makes + ambiguous
1 + "1";        // "11"  (string concat)
"1" - 1;        // 0     (numeric subtraction)
[] + {};        // "[object Object]"
[] == ![];      // true  (the famous one)

// RIGHT: parse at the edge, then trust your types
const n = Number(input);
if (Number.isNaN(n)) throw new Error("not a number");