from pathlib import Path


def theme():
    return (Path.home() / "theme").read_text()


def main():
    print(theme())
