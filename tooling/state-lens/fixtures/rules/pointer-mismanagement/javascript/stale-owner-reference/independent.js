function f() {
  const m = new Map();
  m.set('a', { v: 1 });
  const ref = m.get('a');
  m.set('b', { v: 2 });
  ref.v = 3;
}
