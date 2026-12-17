function reset() { return { port: 80 }; }
function f() {
  let c = { port: 90 };
  c = reset();
  return c.port;
}
