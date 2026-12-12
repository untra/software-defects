function f() {
  const rx1 = new Uint8Array(4);
  const rx2 = new Uint8Array(4);
  const q = rx1.subarray(0, 4);
  rx2.set([9, 8, 7, 6]);
  return q[0];
}
