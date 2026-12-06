from ...snippet_loader import read_snippet

RECIPE = {
    "title": "Integration Crash on Unexpected Input",
    "slug": "integration-crash",
    "intent": "Trusting an external payload's shape, then mutating local state from it.",
    "ingredients": ["impure-functions", "lack-of-input-validation"],
    "cwes": [
        {"id": "CWE-1108", "name": "Excessive Reliance on Global Variables", "url": "https://cwe.mitre.org/data/definitions/1108.html", "role": "base", "from": "impure-functions"},
        {"id": "CWE-20", "name": "Improper Input Validation", "url": "https://cwe.mitre.org/data/definitions/20.html", "role": "base", "from": "lack-of-input-validation"},
        {"id": "CWE-248", "name": "Uncaught Exception", "url": "https://cwe.mitre.org/data/definitions/248.html", "role": "compound"},
        {"id": "CWE-754", "name": "Improper Check for Unusual or Exceptional Conditions", "url": "https://cwe.mitre.org/data/definitions/754.html", "role": "compound"},
    ],
    "languages": [
        {"name": "Python", "slug": "python", "code": read_snippet("compound-defects/runtime-errors/integration-crash/example.py"),
         "explanation": "The crash isn't in your logic -- it's the contract you never enforced at the edge. It appears the first time the integration sends a shape you didn't anticipate.",
         "output": "unexpected: KeyError 'profile' when their API changes\nvalidated: a clear ValidationError you handle, not a 500"},
    ],
}
