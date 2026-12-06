from ...snippet_loader import read_snippet

RECIPE = {
    "title": "Pool-Exhaustion Heisenbug",
    "slug": "pool-exhaustion-heisenbug",
    "intent": "Whether a request succeeds or stalls depends on how many others hold the pool right now -- so the same call passes alone and fails under load.",
    "ingredients": ["resource-contention", "time-money-entropy"],
    "cwes": [
        {"id": "CWE-400", "name": "Uncontrolled Resource Consumption", "url": "https://cwe.mitre.org/data/definitions/400.html", "role": "base", "from": "resource-contention"},
        {"id": "CWE-362", "name": "Race Condition", "url": "https://cwe.mitre.org/data/definitions/362.html", "role": "compound"},
    ],
    "languages": [
        {"name": "Python", "slug": "python", "code": read_snippet("compound-defects/nondeterminism/pool-exhaustion-heisenbug/example.py"),
         "explanation": "With a pool smaller than peak concurrency, whether you get a connection depends on how many requests happen to overlap with yours -- pure timing. It passes alone and fails only in the demo under load. Size for peak and turn a missed acquire into explicit backpressure, not a silent None.",
         "output": "contended: intermittent None -> AttributeError under concurrency\nright: explicit ServiceBusy; outcome no longer depends on who else is in flight"},
    ],
}
