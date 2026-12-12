function f() {
  const m = new Map();
  m.set('k', { v: 1 });
  let ref = m.get('k');
  m.set('k', { v: 2 });
  ref = m.get('k');
  ref.v = 3;
}
