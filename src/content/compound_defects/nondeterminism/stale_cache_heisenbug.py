from ...snippet_loader import read_snippet

RECIPE = {
    "title": "Stale-Cache Heisenbug",
    "slug": "stale-cache-heisenbug",
    "intent": "Caching a result that depends on hidden mutable state serves the old answer forever — nobody invalidated it.",
    "ingredients": ["cache-invalidation", "impure-functions"],
    "cwes": [
        {"id": "CWE-1108", "name": "Excessive Reliance on Global Variables", "url": "https://cwe.mitre.org/data/definitions/1108.html", "role": "base", "from": "impure-functions"},
        {"id": "CWE-471", "name": "Modification of Assumed-Immutable Data (MAID)", "url": "https://cwe.mitre.org/data/definitions/471.html", "role": "compound"},
    ],
    "languages": [
        {"name": "Python", "slug": "python", "code": read_snippet("compound-defects/nondeterminism/stale-cache-heisenbug/example.py"),
         "explanation": "The first call freezes a value computed from a global that later moves. Whether you see fresh or stale output depends on call order and cache warmth.",
         "output": "stale: first call wins; later TAX_RATE changes ignored\nright: result tracks its inputs, every call"},
    ],
}
