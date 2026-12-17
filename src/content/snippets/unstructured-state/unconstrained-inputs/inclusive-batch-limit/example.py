MAX_ITEMS = 3

for count in (MAX_ITEMS - 1, MAX_ITEMS, MAX_ITEMS + 1):
    faulty_rejection = count >= MAX_ITEMS
    fixed_rejection = count > MAX_ITEMS
    print(count, faulty_rejection, fixed_rejection)
