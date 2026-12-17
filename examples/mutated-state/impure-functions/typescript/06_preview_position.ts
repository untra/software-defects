function preview(positions: Map<string, number>, name: string) {
  const position = (positions.get(name) ?? 0) + 1;
  positions.set(name, position);
  return position;
}

const flagName = "tag";
const positions = new Map<string, number>();
const first = preview(positions, flagName);
const second = preview(positions, flagName);
console.log(first, second, positions.get(flagName) ?? 0);
