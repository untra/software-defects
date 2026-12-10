function preview(positions, name) {
  const position = (positions.get(name) ?? 0) + 1;
  positions.set(name, position);
  return position;
}

const flagName = "tag";
const positions = new Map();
const first = preview(positions, flagName);
const second = preview(positions, flagName);
console.log(first, second, positions.get(flagName) ?? 0);
