def reset(c):
    c = {'port': 80}
def f():
    c = {'port': 90}
    other = {'port': 10}
    reset(other)
    return c['port']
