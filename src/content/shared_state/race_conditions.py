from ..snippet_loader import read_snippet

LESSON = {
    "slug": "race-conditions",
    "cwes": [
        {"id": "CWE-362", "name": "Concurrent Execution using Shared Resource with Improper Synchronization ('Race Condition')", "url": "https://cwe.mitre.org/data/definitions/362.html"},
        {"id": "CWE-367", "name": "Time-of-check Time-of-use (TOCTOU) Race Condition", "url": "https://cwe.mitre.org/data/definitions/367.html"},
        {"id": "CWE-366", "name": "Race Condition within a Thread", "url": "https://cwe.mitre.org/data/definitions/366.html"},
    ],
    "name": "Race Conditions",
    "tagline": "timing, not logic, picks the answer",
    "essence": "When two actors touch one value at once, the interleaving decides the (wrong) result.",
    "description": "Two threads read-modify-write the same state, and the order they happen to interleave — not your code — chooses what survives.",
    "examples": [
        {
            "title": "Lost-Update Counter",
            "intent": "Two actors read-modify-write the same value, and the interleaving loses updates.",
            "languages": [
                {"name": "Python", "slug": "python", "code": read_snippet("shared-state/race-conditions/lost-update-counter/example.py"),
                 "explanation": "counter += 1 is three operations. Without a lock, two threads interleave and lose updates.",
                 "output": "racy:  counter = 137422  (lost updates)\nlocked: counter = 200000  (correct)"},
                {"name": "Go", "slug": "go", "code": read_snippet("shared-state/race-conditions/lost-update-counter/example.go"),
                 "explanation": "Go ships a race detector. Run it in CI and the data race fails the build instead of production.",
                 "output": "go test -race: WARNING: DATA RACE\nwith mutex:    clean, deterministic"},
                {"name": "Rust", "slug": "rust", "code": read_snippet("shared-state/race-conditions/lost-update-counter/example.rs"),
                 "explanation": "The borrow checker enforces 'shared XOR mutable' at compile time. A data race is not expressible.",
                 "output": "raw shared &mut across threads: won't compile\nArc<Mutex<T>>: safe, checked statically"},
            ],
        },
        {
            "title": "Check-Then-Act (TOCTOU)",
            "intent": "The gap between testing a condition and acting on it is where a second actor slips in.",
            "languages": [
                {"name": "Java", "slug": "java", "code": read_snippet("shared-state/race-conditions/check-then-act-toctou/example.java"),
                 "explanation": "The gap between the check and the act is where the race lives. compareAndSet closes it atomically.",
                 "output": "naive:  two Service instances under load\nCAS:    exactly one wins, the rest reuse it"},
                {"name": "Python", "slug": "python", "code": read_snippet("shared-state/race-conditions/check-then-act-toctou/example.py"),
                 "explanation": "Reading 'is it free?' and writing 'claim it' must be one indivisible step, or two callers both win the check.",
                 "output": "unlocked: two duplicate accounts created\nlocked:   one wins, the other sees it taken"},
            ],
        },
    ],
}
