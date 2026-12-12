function f(): number {
  const bufA = new ArrayBuffer(8);
  const bufB = new ArrayBuffer(8);
  const view = new Uint8Array(bufA);
  structuredClone(bufB, { transfer: [bufB] });
  return view.reduce((a, b) => a + b, 0);
}
