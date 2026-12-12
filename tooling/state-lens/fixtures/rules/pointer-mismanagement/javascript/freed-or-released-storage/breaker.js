function f() {
  const buf = new ArrayBuffer(8);
  const view = new Uint8Array(buf);
  const copy = structuredClone(buf);
  return [view.byteLength, copy.byteLength];
}
