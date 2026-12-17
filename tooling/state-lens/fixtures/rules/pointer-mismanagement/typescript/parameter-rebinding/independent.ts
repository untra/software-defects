function reset(c: { port: number }): void { c = { port: 80 }; }
function f(): number {
  let c = { port: 90 };
  let other = { port: 10 };
  reset(other);
  return c.port;
}
