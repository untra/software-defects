from ..snippet_loader import read_snippet

LESSON = {
    "slug": "threading-mutexes",
    "cwes": [
        {"id": "CWE-667", "name": "Improper Locking", "url": "https://cwe.mitre.org/data/definitions/667.html"},
        {"id": "CWE-833", "name": "Deadlock", "url": "https://cwe.mitre.org/data/definitions/833.html"},
        {"id": "CWE-820", "name": "Missing Synchronization", "url": "https://cwe.mitre.org/data/definitions/820.html"},
    ],
    "name": "Threading & Mutexes",
    "tagline": "locks held, ordered, or forgotten",
    "essence": "The lock that protects you from a race is the lock that deadlocks you.",
    "description": "Mutexes serialize access — until one is acquired out of order (deadlock) or retried in lockstep (livelock). Both achieve nothing.",
    "examples": [
        {
            "title": "Deadlock: Acquire in One Order",
            "intent": "Two locks taken in opposite orders freeze forever, each thread waiting on the other.",
            "languages": [
                {"name": "Python", "slug": "python", "code": read_snippet("shared-state/threading-mutexes/deadlock-acquire-in-one-order/example.py"),
                 "explanation": "Deadlock needs a cycle in the wait graph. Acquire locks in one consistent order and the cycle can't form.",
                 "output": "unordered: threads freeze, NOTHING ACHIEVED\nordered:   no cycle, transfers complete"},
                {"name": "Java", "slug": "java", "code": read_snippet("shared-state/threading-mutexes/deadlock-acquire-in-one-order/example.java"),
                 "explanation": "transfer(x, y) and transfer(y, x) grab the locks in opposite orders. Sorting by a stable key gives every thread the same order.",
                 "output": "by-arg order: two transfers deadlock\nby-id order:  no cycle possible"},
            ],
        },
        {
            "title": "Livelock: Back Off With Jitter",
            "intent": "Both threads politely release and retry in lockstep, busy forever, achieving nothing.",
            "languages": [
                {"name": "Java", "slug": "java", "code": read_snippet("shared-state/threading-mutexes/livelock-back-off-with-jitter/example.java"),
                 "explanation": "Livelock is deadlock's busy cousin: lots of activity, zero progress. Random jitter desynchronizes the retries.",
                 "output": "lockstep: SO MUCH IS HAPPENING, nothing done\njitter:   one thread wins, work proceeds"},
                {"name": "Go", "slug": "go", "code": read_snippet("shared-state/threading-mutexes/livelock-back-off-with-jitter/example.go"),
                 "explanation": "Tight retry loops keep two actors in sync so neither makes progress. Growing, jittered sleeps break the symmetry.",
                 "output": "no backoff: 100% CPU, no progress\nbackoff:    one acquires, the other follows"},
            ],
        },
    ],
}
