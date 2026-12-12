// 0, "", NaN, null, undefined are ALL falsy
function setQuantity(q) {
  if (!q) q = 1;       // BUG: a real order of 0 becomes 1
  return q;
}

// RIGHT: test for absence, not falsiness
function setQuantity(q) {
  return q ?? 1;       // only null / undefined fall through
}