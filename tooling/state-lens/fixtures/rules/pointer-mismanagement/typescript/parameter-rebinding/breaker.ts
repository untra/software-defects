function reset(c: { port: number }): void { c = { port: 80 }; }
function f(): number {
  let c = { port: 90 };
  reset(c);
  c = { port: 80 };
  return c.port;
}
