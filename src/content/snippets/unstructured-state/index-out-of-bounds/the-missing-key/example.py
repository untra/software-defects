ages = {'Jim': 30, 'Pam': 28, 'Kevin': 33}

# WRONG: assumes the key exists
ages['Michael']                 # KeyError: 'Michael'

# RIGHT: ask for it safely, or validate the shape first
ages.get('Michael', None)       # None
if 'Michael' in ages:
    use(ages['Michael'])