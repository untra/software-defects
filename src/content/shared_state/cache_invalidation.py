from ..snippet_loader import read_snippet

LESSON = {
    "slug": "cache-invalidation",
    "cwes": [
        {"id": "CWE-349", "name": "Acceptance of Extraneous Untrusted Data With Trusted Data", "url": "https://cwe.mitre.org/data/definitions/349.html"},
        {"id": "CWE-524", "name": "Use of Cache Containing Sensitive Information", "url": "https://cwe.mitre.org/data/definitions/524.html"},
        {"id": "CWE-193", "name": "Off-by-one Error", "url": "https://cwe.mitre.org/data/definitions/193.html",
         "applies_when": "The cache serves an entry on the first invalid tick."},
    ],
    "name": "Cache Invalidation",
    "tagline": "stale data, served with confidence",
    "essence": "A write that does not invalidate is a bug waiting for the next read.",
    "description": "Invalidation isn't a footnote — it's business logic, a work order that takes a process and happens now. One of the two hard problems.",
    "two_hard_note": "cache invalidation",
    "examples": [
        {
            "title": "Stale Reads After a Write",
            "intent": "Cache forever, never invalidate, and every reader sees the pre-update world.",
            "languages": [
                {"name": "Python", "slug": "python", "code": read_snippet("shared-state/cache-invalidation/stale-reads-after-a-write/example.py"),
                 "explanation": "A write that doesn't invalidate the cache is a bug waiting for the next read. Invalidation is a process, and it happens right now.",
                 "output": "no invalidation: reads show pre-update data forever\non-write pop:    next read is fresh from db"},
                {"name": "Go", "slug": "go", "code": read_snippet("shared-state/cache-invalidation/stale-reads-after-a-write/example.go"),
                 "explanation": "The cache is part of your write path, not a side concern. If a write doesn't touch it, the cache lies until eviction.",
                 "output": "no delete: cached read stays stale indefinitely\nwith delete: next read reflects the write"},
            ],
        },
        {
            "title": "Thundering Herd on Expiry",
            "intent": "Everything expires at the same instant and every miss stampedes the database.",
            "languages": [
                {"name": "Go", "slug": "go", "code": read_snippet("shared-state/cache-invalidation/thundering-herd-on-expiry/example.go"),
                 "explanation": "If everything expires at the same instant, every miss hits the database simultaneously. Jittered TTLs smear the load.",
                 "output": "fixed TTL: synchronized stampede on the DB\njitter:    misses spread across a 15s window"},
                {"name": "Python", "slug": "python", "code": read_snippet("shared-state/cache-invalidation/thundering-herd-on-expiry/example.py"),
                 "explanation": "On a cold hot key, every concurrent reader recomputes it. A per-key lock collapses the herd to a single load.",
                 "output": "naive:        N concurrent misses -> N expensive() calls\nsingle-flight: 1 call, the rest reuse the result"},
            ],
        },
        {
            "title": "First expired tick",
            "intent": "The cache serves an entry on the first invalid tick.",
            "languages": [
                {"name": "Python", "slug": "python", "code": read_snippet("shared-state/cache-invalidation/first-expired-tick/example.py"),
                 "explanation": "Each row shows the input, the faulty result, and the corrected result.",
                 "output": "9 25 25\n10 25 miss\n11 miss miss"},
            ],
        },
    ],
}
