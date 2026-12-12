function f(): number {
  const buf = new ArrayBuffer(8);
  const view = new Uint8Array(buf);
  const sum = view.reduce((a, b) => a + b, 0);
  structuredClone(buf, { transfer: [buf] });
  return sum;
}
