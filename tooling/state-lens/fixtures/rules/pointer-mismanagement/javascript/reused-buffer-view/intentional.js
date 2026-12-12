function f() {
  const rx = new Uint8Array(4);
  const q = rx.subarray(0, 4);
  const v = q[0];
  rx.set([9, 8, 7, 6]);
  return v;
}
