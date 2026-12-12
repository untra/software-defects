export function leader(names: readonly string[]): string {
  const ordered = [...names].sort();
  return ordered[0];
}
