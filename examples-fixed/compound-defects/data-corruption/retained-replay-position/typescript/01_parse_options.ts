function advance(positions: Map<string, number>, name: string) {
  const position = (positions.get(name) ?? 0) + 1;
  positions.set(name, position);
  return position;
}

class Run {
  applied = new Map<string, number>();
  values: string[] = [];

  parse(args: string[]) {
    const positions = new Map<string, number>();
    for (const arg of args) {
      const [name, value] = arg.split("=");
      const ordinal = advance(positions, name);
      if (ordinal > (this.applied.get(name) ?? 0)) {
        this.values.push(value);
        this.applied.set(name, ordinal);
      }
    }
  }
}

const run = new Run();
run.parse(["--tag=a", "--tag=b"]);
run.parse(["--tag=a", "--tag=b", "--tag=c"]);
console.log(run.values.join(","));
