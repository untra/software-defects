function f(): number {
  const buf = new ArrayBuffer(4);
  const w = new Uint8Array(buf);
  const v = new DataView(buf);
  const h = v.getUint16(0);
  w.set([0, 9, 0, 8]);
  return h;
}
