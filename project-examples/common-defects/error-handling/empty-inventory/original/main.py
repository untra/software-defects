from pathlib import Path
from loader import load

for name in ("empty.txt", "missing.txt"):
    try:
        print(len(load(Path(name))))
    except FileNotFoundError:
        print("missing")
