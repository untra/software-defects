function reset(c: { port: number }): void { c = { port: 80 }; }
function f(): number {
  let c = { port: 90 };
  reset(c);
  return c.port;
}
