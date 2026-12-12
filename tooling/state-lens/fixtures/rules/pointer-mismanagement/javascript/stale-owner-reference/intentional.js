function f() {
  const m = new Map();
  m.set('k', { v: 1 });
  const ref = m.get('k');
  ref.v = 3;
  m.set('k', { v: 2 });
}
