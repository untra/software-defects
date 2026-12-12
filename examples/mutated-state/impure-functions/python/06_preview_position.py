def preview(positions, name):
    positions[name] = positions.get(name, 0) + 1
    return positions[name]


name = "tag"
positions = {}
first = preview(positions, name)
second = preview(positions, name)
print(first, second, positions.get(name, 0))
