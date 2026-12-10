def preview(position):
    return position + 1


name = "tag"
positions = {}
first = preview(positions.get(name, 0))
second = preview(positions.get(name, 0))
print(first, second, positions.get(name, 0))
positions[name] = second
print("consumed", positions[name])
