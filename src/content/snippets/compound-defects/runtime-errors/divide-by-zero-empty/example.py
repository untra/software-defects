# SMELL: average a list that can be empty; the denominator reaches zero.
# (var/let/mut x divide by zero)
total = sum(values)
count = len(values)            # 0 when the input is empty
avg = total / count            # ZeroDivisionError, first seen on real data

# RIGHT: guard the exceptional input before you divide.
avg = total / count if count else 0.0