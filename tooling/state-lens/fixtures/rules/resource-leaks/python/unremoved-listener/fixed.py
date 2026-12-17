listeners = []


def handle(name):
    cb = lambda text: text
    listeners.append(cb)
    try:
        return name
    finally:
        listeners.remove(cb)
