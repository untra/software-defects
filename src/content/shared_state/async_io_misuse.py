from ..snippet_loader import read_snippet

LESSON = {
    "slug": "async-io-misuse",
    "cwes": [
        {"id": "CWE-362", "name": "Concurrent Execution using Shared Resource with Improper Synchronization ('Race Condition')", "url": "https://cwe.mitre.org/data/definitions/362.html"},
        {"id": "CWE-662", "name": "Improper Synchronization", "url": "https://cwe.mitre.org/data/definitions/662.html"},
        {"id": "CWE-696", "name": "Incorrect Behavior Order", "url": "https://cwe.mitre.org/data/definitions/696.html"},
    ],
    "name": "Async IO Misuse",
    "tagline": "messages sent, never delivered",
    "essence": "Fire-and-forget work drops results and failures no one notices are gone.",
    "description": "Floating promises, un-awaited tasks, and unhandled rejections: async work whose ordering and errors vanish. The computer's undeliverable mail.",
    "examples": [
        {
            "title": "Floating Promises",
            "intent": "Promises no one awaits run in undefined order and swallow their own errors.",
            "languages": [
                {"name": "JavaScript", "slug": "javascript", "code": read_snippet("shared-state/async-io-misuse/floating-promises/example.js"),
                 "explanation": "forEach ignores the returned promises, so doNext() races ahead and rejections are swallowed. allSettled waits and reports.",
                 "output": "forEach: doNext() runs early; errors lost\nallSettled: waits for all; failures collected"},
                {"name": "Python", "slug": "python", "code": read_snippet("shared-state/async-io-misuse/floating-promises/example.py"),
                 "explanation": "An un-awaited task can be garbage-collected before it finishes. gather() keeps references and re-raises errors.",
                 "output": "create_task only: 'Task was destroyed but it is pending!'\ngather:           all complete or first error raised"},
            ],
        },
        {
            "title": "Awaiting in a Loop",
            "intent": "Awaiting each call in turn serializes I/O that could have run concurrently.",
            "languages": [
                {"name": "JavaScript", "slug": "javascript", "code": read_snippet("shared-state/async-io-misuse/awaiting-in-a-loop/example.js"),
                 "explanation": "Each await blocks the next iteration, so total time is the sum of every request. Promise.all overlaps them.",
                 "output": "serial:      ~1.2s for 20 ids\nPromise.all: ~60ms (bounded by the slowest)"},
                {"name": "Python", "slug": "python", "code": read_snippet("shared-state/async-io-misuse/awaiting-in-a-loop/example.py"),
                 "explanation": "await suspends the coroutine until that one call returns before starting the next. gather lets them run at the same time.",
                 "output": "serial: sum of every request's latency\ngather: bounded by the slowest single request"},
            ],
        },
    ],
}
