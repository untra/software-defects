from ...snippet_loader import read_snippet

RECIPE = {
    "title": "TOCTOU Race (Check-Then-Act)",
    "slug": "toctou-race",
    "intent": "The gap between checking a resource and using it is a window another actor can slip through — so the bug only fires when the interleaving lines up.",
    "ingredients": ["race-conditions", "improper-initialization"],
    "cwes": [
        {"id": "CWE-665", "name": "Improper Initialization", "url": "https://cwe.mitre.org/data/definitions/665.html", "role": "base", "from": "improper-initialization"},
        {"id": "CWE-362", "name": "Race Condition", "url": "https://cwe.mitre.org/data/definitions/362.html", "role": "base", "from": "race-conditions"},
        {"id": "CWE-367", "name": "Time-of-check Time-of-use (TOCTOU) Race Condition", "url": "https://cwe.mitre.org/data/definitions/367.html", "role": "compound"},
    ],
    "languages": [
        {"name": "Python", "slug": "python", "code": read_snippet("compound-defects/nondeterminism/toctou-race/example.py"),
         "explanation": "The window between the existence check and the create is something another actor can race into. It surfaces only when threads interleave just so -- the textbook 'can't reproduce it.'",
         "output": "race:  intermittent FileExistsError under concurrency\nright: deterministic, no check-use gap"},
    ],
}
