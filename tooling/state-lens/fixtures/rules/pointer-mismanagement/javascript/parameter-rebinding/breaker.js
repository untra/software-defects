function reset(c) { c = { port: 80 }; }
function f() {
  let c = { port: 90 };
  reset(c);
  c = { port: 80 };
  return c.port;
}
