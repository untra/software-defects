function f() {
  const m = new Map();
  m.set('k', { v: 1 });
  m.set('k', { v: 2 });
  const ref = m.get('k');
  ref.v = 3;
}
