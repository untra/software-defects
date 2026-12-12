from ...snippet_loader import read_snippet

RECIPE = {
    "title": "Unbounded Input → Quadratic Blowup",
    "slug": "quadratic-blowup",
    "intent": "An accumulating loop with no cap on input size turns a linear scan into O(n²) — fine in dev, fatal on real volume.",
    "ingredients": ["for-loop-control-flow", "unconstrained-inputs"],
    "cwes": [
        {"id": "CWE-834", "name": "Excessive Iteration", "url": "https://cwe.mitre.org/data/definitions/834.html", "role": "base", "from": "for-loop-control-flow"},
        {"id": "CWE-1284", "name": "Improper Validation of Specified Quantity in Input", "url": "https://cwe.mitre.org/data/definitions/1284.html", "role": "base", "from": "unconstrained-inputs"},
        {"id": "CWE-400", "name": "Uncontrolled Resource Consumption", "url": "https://cwe.mitre.org/data/definitions/400.html", "role": "compound"},
        {"id": "CWE-407", "name": "Inefficient Algorithmic Complexity", "url": "https://cwe.mitre.org/data/definitions/407.html", "role": "compound"},
    ],
    "languages": [
        {"name": "Python", "slug": "python", "code": read_snippet("compound-defects/runtime-errors/quadratic-blowup/example.py"),
         "explanation": "A linear scan inside the loop makes the whole pass quadratic; with no cap on input size, an input two orders of magnitude past the test data turns milliseconds into minutes. The failure -- a timeout or OOM kill -- is first seen on real volume.",
         "output": "unbounded: 100k-row input -> request times out, worker OOM-killed\nbounded:   oversize input rejected; set lookup stays O(n)"},
    ],
}
