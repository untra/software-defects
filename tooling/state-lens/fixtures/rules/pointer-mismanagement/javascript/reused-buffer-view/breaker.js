function f() {
  const rx = new Uint8Array(4);
  const q = rx.slice(0, 4);
  rx.fill(0);
  return q[0];
}
