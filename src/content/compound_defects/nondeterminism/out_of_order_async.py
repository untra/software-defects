from ...snippet_loader import read_snippet

RECIPE = {
    "title": "Out-of-Order Async Completion",
    "slug": "out-of-order-async",
    "intent": "Two requests write one variable; whichever resolves last wins — and completion order isn't the order you asked in.",
    "ingredients": ["var-let-mut", "async-io-misuse"],
    "cwes": [
        {"id": "CWE-563", "name": "Assignment to Variable without Use", "url": "https://cwe.mitre.org/data/definitions/563.html", "role": "base", "from": "var-let-mut"},
        {"id": "CWE-662", "name": "Improper Synchronization", "url": "https://cwe.mitre.org/data/definitions/662.html", "role": "base", "from": "async-io-misuse"},
        {"id": "CWE-362", "name": "Race Condition", "url": "https://cwe.mitre.org/data/definitions/362.html", "role": "compound"},
        {"id": "CWE-696", "name": "Incorrect Behavior Order", "url": "https://cwe.mitre.org/data/definitions/696.html", "role": "compound"},
    ],
    "languages": [
        {"name": "JavaScript", "slug": "javascript", "code": read_snippet("compound-defects/nondeterminism/out-of-order-async/example.js"),
         "explanation": "Async completions arrive in an order the code never fixed; a mutable, shared 'results' lets whichever finishes last win. Type fast and an earlier request's answer can clobber the one you are looking at.",
         "output": "race:  a slow 'a' lands after 'ab' and overwrites it\nright: stale responses dropped; newest query always wins"},
    ],
}
