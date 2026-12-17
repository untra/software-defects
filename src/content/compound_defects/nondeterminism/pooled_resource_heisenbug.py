from ...snippet_loader import read_snippet

RECIPE = {
    "title": "Pooled-Resource Heisenbug",
    "slug": "pooled-resource-heisenbug",
    "intent": "A pooled connection carries un-reset state from a prior borrower, so your result depends on who held it before you.",
    "ingredients": ["impure-functions", "resource-leaks"],
    "cwes": [
        {"id": "CWE-404", "name": "Improper Resource Shutdown or Release", "url": "https://cwe.mitre.org/data/definitions/404.html", "role": "base", "from": "resource-leaks"},
        {"id": "CWE-1108", "name": "Excessive Reliance on Global Variables", "url": "https://cwe.mitre.org/data/definitions/1108.html", "role": "base", "from": "impure-functions"},
        {"id": "CWE-459", "name": "Incomplete Cleanup", "url": "https://cwe.mitre.org/data/definitions/459.html", "role": "compound"},
    ],
    "languages": [
        {"name": "Python", "slug": "python", "code": read_snippet("compound-defects/nondeterminism/pooled-resource-heisenbug/example.py"),
         "explanation": "A connection returned to the pool without being reset leaks its session state to the next borrower. The result depends on which pooled object you draw and what ran on it before -- the textbook Heisenbug that vanishes when you add logging or run it alone.",
         "output": "leaked: results depend on the prior borrower's leftover state\nright: connection reset on borrow/return -- deterministic every draw"},
    ],
}
