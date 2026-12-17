const mean = xs => xs.reduce((a, b) => a + b, 0) / xs.length;
mean([]);            // NaN -- and NaN spreads silently

// RIGHT: handle the empty case, return a Result-like value
const mean = xs =>
  xs.length === 0
    ? { ok: false }
    : { ok: true, value: xs.reduce((a, b) => a + b, 0) / xs.length };