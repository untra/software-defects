function main() {
  const rxBuffer = new Uint8Array(4);
  rxBuffer.set([10, 20, 30, 40]);
  const queued = rxBuffer.subarray(0, 4);
  rxBuffer.set([99, 98, 97, 96]);
  console.log(`queued=${Array.from(queued).join(",")}`);
}

main();
