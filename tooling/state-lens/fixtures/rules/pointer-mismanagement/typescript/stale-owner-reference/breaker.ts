function f(): void {
  const m = new Map<string, { v: number }>();
  m.set('k', { v: 1 });
  let ref = m.get('k');
  m.set('k', { v: 2 });
  ref = m.get('k');
  if (ref) { ref.v = 3; }
}
