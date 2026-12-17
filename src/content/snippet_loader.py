from pathlib import Path

SNIPPETS_DIR = Path(__file__).with_name("snippets")


def read_snippet(path: str) -> str:
    return (SNIPPETS_DIR / path).read_bytes().decode("utf-8")
