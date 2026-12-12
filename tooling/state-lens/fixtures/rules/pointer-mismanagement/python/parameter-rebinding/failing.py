def reset(c):
    c = {'port': 80}
def f():
    c = {'port': 90}
    reset(c)
    return c['port']
