function reset(c) { c = { port: 80 }; }
function f() {
  let c = { port: 90 };
  let other = { port: 10 };
  reset(other);
  return c.port;
}
