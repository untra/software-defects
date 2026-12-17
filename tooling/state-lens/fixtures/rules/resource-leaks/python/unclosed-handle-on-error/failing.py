class Handle:
    def write(self, text):
        raise OSError("disk full")

    def close(self):
        pass


def main():
    handle = Handle()
    try:
        handle.write("ada")
        handle.close()
    except OSError:
        pass
