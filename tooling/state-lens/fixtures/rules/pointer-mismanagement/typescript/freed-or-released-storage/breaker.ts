function f(): number {
  const buf = new ArrayBuffer(8);
  const view = new Uint8Array(buf);
  structuredClone(buf);
  return view.byteLength;
}
