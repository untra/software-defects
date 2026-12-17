export function leader(names: string[]): string {
  names.sort();
  return names[0];
}
