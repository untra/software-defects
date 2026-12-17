from ...snippet_loader import read_snippet

RECIPE = {
    "title": "Shape-Drift AttributeError",
    "slug": "shape-drift",
    "intent": "An attribute set on only some code paths, read on a path that assumes it always exists.",
    "ingredients": ["improper-initialization", "duck-typing-without-contracts"],
    "cwes": [
        {"id": "CWE-20", "name": "Improper Input Validation", "url": "https://cwe.mitre.org/data/definitions/20.html", "role": "base", "from": "duck-typing-without-contracts"},
        {"id": "CWE-908", "name": "Use of Uninitialized Resource", "url": "https://cwe.mitre.org/data/definitions/908.html", "role": "base", "from": "improper-initialization"},
        {"id": "CWE-754", "name": "Improper Check for Unusual or Exceptional Conditions", "url": "https://cwe.mitre.org/data/definitions/754.html", "role": "compound"},
    ],
    "languages": [
        {"name": "Python", "slug": "python", "code": read_snippet("compound-defects/runtime-errors/shape-drift/example.py"),
         "explanation": "Because result is added on only one branch, every other path reaches for an attribute that was never set. Duck typing hides it until the missing-attribute path runs on real data -- an AttributeError live, not in dev.",
         "output": "drift: AttributeError: 'Job' object has no attribute 'result'\nright: field present from construction; absence handled as None"},
    ],
}
