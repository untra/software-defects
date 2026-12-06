// JS won't throw -- it returns Infinity or NaN, which spreads
5 / 0;        // Infinity
0 / 0;        // NaN
[Infinity].map(x => x * 2);   // [Infinity], silently wrong

// RIGHT: validate, return a Result-like value
const current = (v, r) =>
  r === 0 ? { ok: false, error: "r is zero" } : { ok: true, value: v / r };