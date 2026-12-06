from ..snippet_loader import read_snippet

LESSON = {
    "slug": "cross-boundary-state-exposure",
    "cwes": [
        {"id": "CWE-488", "name": "Exposure of Data Element to Wrong Session", "url": "https://cwe.mitre.org/data/definitions/488.html"},
        {"id": "CWE-543", "name": "Use of Singleton Pattern Without Synchronization in a Multithreaded Context", "url": "https://cwe.mitre.org/data/definitions/543.html"},
        {"id": "CWE-567", "name": "Unsynchronized Access to Shared Data in a Multithreaded Context", "url": "https://cwe.mitre.org/data/definitions/567.html"},
        {"id": "CWE-1108", "name": "Excessive Reliance on Global Variables", "url": "https://cwe.mitre.org/data/definitions/1108.html"},
    ],
    "name": "Cross-Boundary State Exposure",
    "tagline": "one actor's data, served to another",
    "essence": "Per-actor state parked in a shared singleton, global, or pool bleeds across the boundary that was meant to keep actors apart.",
    "description": "A singleton, module global, or pooled object is reused across requests, threads, or sessions without resetting its per-actor fields. Whoever touched it last leaves their data for whoever touches it next — so one user is handed another's state.",
    "examples": [
        {
            "title": "Shared Singleton Holds Per-Request State",
            "intent": "A single shared object with mutable, per-call state lets concurrent actors overwrite and read each other's data.",
            "languages": [
                {"name": "Java", "slug": "java", "code": read_snippet("shared-state/cross-boundary-state-exposure/shared-singleton-holds-per-request-state/example.java"),
                 "explanation": "SimpleDateFormat is not thread-safe; a static instance shares one mutable Calendar, so concurrent threads corrupt each other's formatting.",
                 "output": "shared:   garbled / interleaved dates under load\nper-call: every thread formats its own date correctly"},
                {"name": "Python", "slug": "python", "code": read_snippet("shared-state/cross-boundary-state-exposure/shared-singleton-holds-per-request-state/example.py"),
                 "explanation": "A module global is one slot shared by every concurrent request; the last writer wins and everyone else reads its value.",
                 "output": "global:   request B's action logged under user A\nper-call: each request keeps its own user"},
            ],
        },
        {
            "title": "Pooled Object Reused Without Reset",
            "intent": "An object returned to a pool still carrying its last user's fields hands that data to the next borrower.",
            "languages": [
                {"name": "Python", "slug": "python", "code": read_snippet("shared-state/cross-boundary-state-exposure/pooled-object-reused-without-reset/example.py"),
                 "explanation": "A pool recycles objects for speed; if per-actor fields are not reset on borrow, the previous borrower's identity leaks into the next request.",
                 "output": "no reset: request acts under the prior user's identity\nreset:    each borrow starts from a clean object"},
                {"name": "Java", "slug": "java", "code": read_snippet("shared-state/cross-boundary-state-exposure/pooled-object-reused-without-reset/example.java"),
                 "explanation": "Servlet/worker threads are pooled and reused; a ThreadLocal left set bleeds into the next request that lands on the same thread.",
                 "output": "leak:  next request inherits the prior user via ThreadLocal\nremove: state cleared before the thread is reused"},
            ],
        },
    ],
}
