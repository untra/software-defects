function reset(): { port: number } { return { port: 80 }; }
function f(): number {
  let c = { port: 90 };
  c = reset();
  return c.port;
}
