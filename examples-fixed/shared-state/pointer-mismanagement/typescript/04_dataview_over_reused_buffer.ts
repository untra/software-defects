function main(): void {
  const frameBuffer = new ArrayBuffer(4);
  const writer = new Uint8Array(frameBuffer);
  writer.set([0, 1, 0, 2]);
  const snapshot = frameBuffer.slice(0);
  const parsed = new DataView(snapshot);
  writer.set([0, 9, 0, 8]);
  console.log(`header=${parsed.getUint16(0)}`);
}

main();
