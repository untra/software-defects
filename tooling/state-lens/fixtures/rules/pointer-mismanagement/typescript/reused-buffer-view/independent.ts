function f(): number {
  const buf1 = new ArrayBuffer(4);
  const buf2 = new ArrayBuffer(4);
  const w = new Uint8Array(buf2);
  const v = new DataView(buf1);
  w.set([0, 9, 0, 8]);
  return v.getUint16(0);
}
