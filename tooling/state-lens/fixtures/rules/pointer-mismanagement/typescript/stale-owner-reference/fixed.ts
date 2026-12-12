function f(): void {
  const m = new Map<string, { v: number }>();
  m.set('k', { v: 1 });
  m.set('k', { v: 2 });
  const ref = m.get('k');
  if (ref) { ref.v = 3; }
}
