from ...snippet_loader import read_snippet

RECIPE = {
    "title": "Lost Update (Read-Modify-Write Race)",
    "slug": "lost-update",
    "intent": "Incrementing shared state is three steps — read, add, write — and without a lock two actors overwrite each other's result.",
    "ingredients": ["threading-mutexes", "increment-decrement-operators"],
    "cwes": [
        {"id": "CWE-362", "name": "Race Condition", "url": "https://cwe.mitre.org/data/definitions/362.html", "role": "base", "from": "threading-mutexes"},
        {"id": "CWE-567", "name": "Unsynchronized Access to Shared Data in a Multithreaded Context", "url": "https://cwe.mitre.org/data/definitions/567.html", "role": "compound"},
    ],
    "languages": [
        {"name": "Python", "slug": "python", "code": read_snippet("compound-defects/nondeterminism/lost-update/example.py"),
         "explanation": "Two threads read the same value, both add one, both write back -- one increment vanishes. The final count differs every run.",
         "output": "race:  balance = 987 (varies every run)\nright: balance = 1000 (always)"},
    ],
}
