function f(): number {
  const buf = new ArrayBuffer(4);
  const w = new Uint8Array(buf);
  const v = new DataView(buf);
  w.set([0, 9, 0, 8]);
  return v.getUint16(0);
}
