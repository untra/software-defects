from ..snippet_loader import read_snippet

LESSON = {
    "slug": "stack-overflow",
    "cwes": [
        {"id": "CWE-674", "name": "Uncontrolled Recursion", "url": "https://cwe.mitre.org/data/definitions/674.html"},
        {"id": "CWE-121", "name": "Stack-based Buffer Overflow", "url": "https://cwe.mitre.org/data/definitions/121.html"},
        {"id": "CWE-787", "name": "Out-of-bounds Write", "url": "https://cwe.mitre.org/data/definitions/787.html"},
    ],
    "name": "Stack Overflow Bugs",
    "tagline": "recursion with no floor",
    "essence": "A call stack that never unwinds, or a heap that never stops growing, runs out of room.",
    "description": "Unbounded recursion exhausts the stack; runaway allocation exhausts the heap and the OOM killer steps in. Either way the program is reaped.",
    "examples": [
        {
            "title": "Unbounded Recursion",
            "intent": "No base case is reached, so the stack grows until it is gone.",
            "languages": [
                {"name": "Python", "slug": "python", "code": read_snippet("shared-state/stack-overflow/unbounded-recursion/example.py"),
                 "explanation": "Python caps recursion at ~1000 frames and raises RecursionError. An explicit loop uses O(1) stack and handles any input.",
                 "output": "recursive: RecursionError at ~1000 frames\niterative: returns, constant stack"},
                {"name": "C", "slug": "c", "code": read_snippet("shared-state/stack-overflow/unbounded-recursion/example.c"),
                 "explanation": "C does not check stack depth. Overflow is undefined behavior — usually a segfault, sometimes silent corruption.",
                 "output": "recursive: segmentation fault (stack overflow)\niterative: returns, constant stack"},
                {"name": "Java", "slug": "java", "code": read_snippet("shared-state/stack-overflow/unbounded-recursion/example.java"),
                 "explanation": "The JVM turns overflow into a catchable StackOverflowError rather than a crash — but it is still a bug, not a recovery strategy.",
                 "output": "recursive: StackOverflowError\niterative: returns, constant stack"},
            ],
        },
        {
            "title": "Runaway Allocation & the OOM Killer",
            "intent": "Holding the whole dataset in memory invites the kernel to reap the process.",
            "languages": [
                {"name": "Python", "slug": "python", "code": read_snippet("shared-state/stack-overflow/runaway-allocation-the-oom-killer/example.py"),
                 "explanation": "fetch_all() loads the entire result set; memory scales with the data and the kernel kills the process. Streaming keeps memory bounded.",
                 "output": "all-in-RAM: Killed  (reaped by the OOM killer)\nstreamed:  steady memory, completes"},
            ],
        },
    ],
}
