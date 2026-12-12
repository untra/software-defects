function f(): number {
  const buf = new ArrayBuffer(4);
  const snap = buf.slice(0);
  const v = new DataView(snap);
  return v.getUint16(0);
}
