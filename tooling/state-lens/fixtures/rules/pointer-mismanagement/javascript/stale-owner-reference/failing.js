function f() {
  const m = new Map();
  m.set('k', { v: 1 });
  const ref = m.get('k');
  m.set('k', { v: 2 });
  ref.v = 3;
}
