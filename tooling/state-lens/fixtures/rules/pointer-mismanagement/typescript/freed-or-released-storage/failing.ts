function f(): number {
  const buf = new ArrayBuffer(8);
  const view = new Uint8Array(buf);
  structuredClone(buf, { transfer: [buf] });
  return view.reduce((a, b) => a + b, 0);
}
