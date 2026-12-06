from ...snippet_loader import read_snippet

RECIPE = {
    "title": "Stale Read From a Lagging Async Replica",
    "slug": "stale-replica-read",
    "intent": "You write to the primary, then read back from a replica that hasn't caught up -- so you act on a value that has already moved, but only when replication lag outruns your round-trip.",
    "ingredients": ["var-let-mut", "async-io-misuse"],
    "cwes": [
        {"id": "CWE-563", "name": "Assignment to Variable without Use", "url": "https://cwe.mitre.org/data/definitions/563.html", "role": "base", "from": "var-let-mut"},
        {"id": "CWE-662", "name": "Improper Synchronization", "url": "https://cwe.mitre.org/data/definitions/662.html", "role": "base", "from": "async-io-misuse"},
        {"id": "CWE-821", "name": "Incorrect Synchronization", "url": "https://cwe.mitre.org/data/definitions/821.html", "role": "compound"},
    ],
    "languages": [
        {"name": "JavaScript", "slug": "javascript", "code": read_snippet("compound-defects/nondeterminism/stale-replica-read/example.js"),
         "explanation": "Eventually-consistent replicas apply writes asynchronously, so a read issued right after a write can observe the prior value -- not a lost update (the data is consistent), just old at the moment you look. It only fails when lag happens to exceed the round-trip, so it survives every local test against a single node. Route read-your-writes reads to the primary or gate on a replication version token.",
         "output": "lagging: the just-written profile reads back as the old one (intermittently)\nright: read-your-writes -> you always observe your own write"},
    ],
}
