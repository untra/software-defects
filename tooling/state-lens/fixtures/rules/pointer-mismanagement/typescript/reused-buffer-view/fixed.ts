function f(): number {
  const buf = new ArrayBuffer(4);
  const w = new Uint8Array(buf);
  const snap = buf.slice(0);
  const v = new DataView(snap);
  w.set([0, 9, 0, 8]);
  return v.getUint16(0);
}
