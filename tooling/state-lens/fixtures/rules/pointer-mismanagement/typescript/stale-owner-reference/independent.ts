function f(): void {
  const m = new Map<string, { v: number }>();
  m.set('a', { v: 1 });
  const ref = m.get('a');
  m.set('b', { v: 2 });
  if (ref) { ref.v = 3; }
}
