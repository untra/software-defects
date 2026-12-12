listeners = []


def handle(name):
    def on_event(text):
        return text
    listeners.append(on_event)
