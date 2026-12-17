# SMELL: what does this do? what is d? what is x?
def proc(d, x):
    return [i for i in d if i[1] > x]

# RIGHT: names carry the intent
def users_older_than(users, min_age):
    return [u for u in users if u.age > min_age]