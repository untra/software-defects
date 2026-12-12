# SMELL: b is not a copy -- it's the same list
a = [1, 2, 3]
b = a
b.append(4)
print(a)        # [1, 2, 3, 4]  <-- a changed too

# RIGHT: copy when you mean a separate value
b = a.copy()    # or list(a) / a[:]
b.append(4)
print(a)        # [1, 2, 3]