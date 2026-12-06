# Python has no block scope either: the loop var leaks
for row in rows:
    if row.done:
        break
print(row)        # <-- 'row' is whatever the loop left behind

# RIGHT: capture what you mean explicitly
last = next((r for r in rows if r.done), None)
print(last)