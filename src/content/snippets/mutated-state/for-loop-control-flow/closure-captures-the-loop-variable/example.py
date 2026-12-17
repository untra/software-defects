# SMELL: lambdas close over the variable, not its value
fns = [lambda: i for i in range(3)]
[f() for f in fns]          # [2, 2, 2]

# RIGHT: bind the current value as a default argument
fns = [lambda i=i: i for i in range(3)]
[f() for f in fns]          # [0, 1, 2]