function preview(position: number) {
  return position + 1;
}

const flagName = "tag";
const positions = new Map<string, number>();
const first = preview(positions.get(flagName) ?? 0);
const second = preview(positions.get(flagName) ?? 0);
console.log(first, second, positions.get(flagName) ?? 0);
positions.set(flagName, second);
console.log("consumed", positions.get(flagName));
