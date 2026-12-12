# SMELL: a counter advanced one step too far indexes past the end.
# (increment / decrement x index out of bounds)
i = 0
while i <= len(rows):          # <= overshoots by one
    process(rows[i])           # IndexError on the last turn -- only for some sizes
    i += 1

# RIGHT: stop before the length; let the language bound the walk.
for row in rows:               # no hand-rolled index to get wrong
    process(row)