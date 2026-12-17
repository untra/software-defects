def reset(c):
    c = {'port': 80}
def f():
    c = {'port': 90}
    reset(c)
    c = {'port': 80}
    return c['port']
