def advance(positions, name):
    positions[name] = positions.get(name, 0) + 1
    return positions[name]


class Run:
    def __init__(self):
        self.positions = {}
        self.applied = {}
        self.values = []

    def parse(self, args):
        positions = self.positions
        for arg in args:
            name, value = arg.split("=", 1)
            ordinal = advance(positions, name)
            if ordinal > self.applied.get(name, 0):
                self.values.append(value)
                self.applied[name] = ordinal


run = Run()
run.parse(["--tag=a", "--tag=b"])
run.parse(["--tag=a", "--tag=b", "--tag=c"])
print(",".join(run.values))
