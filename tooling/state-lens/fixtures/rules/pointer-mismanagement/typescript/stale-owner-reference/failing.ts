function f(): void {
  const m = new Map<string, { v: number }>();
  m.set('k', { v: 1 });
  const ref = m.get('k');
  m.set('k', { v: 2 });
  if (ref) { ref.v = 3; }
}
