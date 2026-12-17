listeners = []


def subscribe(fn):
    listeners.append(fn)


def handle(name):
    subscribe(lambda text: text)
