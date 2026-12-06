from ...snippet_loader import read_snippet

RECIPE = {
    "title": "Temp-File Check-Then-Use Race",
    "slug": "temp-file-race",
    "intent": "A predictable temp path plus a gap between checking and opening it is a window another actor can slip a symlink through -- so the write lands elsewhere only when the timing lines up.",
    "ingredients": ["file-network-access", "time-money-entropy"],
    "cwes": [
        {"id": "CWE-330", "name": "Use of Insufficiently Random Values", "url": "https://cwe.mitre.org/data/definitions/330.html", "role": "base", "from": "time-money-entropy"},
        {"id": "CWE-367", "name": "Time-of-check Time-of-use (TOCTOU) Race Condition", "url": "https://cwe.mitre.org/data/definitions/367.html", "role": "base", "from": "file-network-access"},
        {"id": "CWE-363", "name": "Race Condition Enabling Link Following", "url": "https://cwe.mitre.org/data/definitions/363.html", "role": "compound"},
        {"id": "CWE-59", "name": "Improper Link Resolution Before File Access ('Link Following')", "url": "https://cwe.mitre.org/data/definitions/59.html", "role": "compound"},
    ],
    "languages": [
        {"name": "Python", "slug": "python", "code": read_snippet("compound-defects/nondeterminism/temp-file-race/example.py"),
         "explanation": "The guessable name (from a clock) plus the existence-check-then-open gap is a window: between check and open another actor can drop a symlink, redirecting the write. It fires only when the interleaving lines up -- otherwise it looks fine.",
         "output": "race:  the write follows a planted symlink (only sometimes)\nright: mkstemp creates atomically with O_EXCL -- no window, no follow"},
    ],
}
