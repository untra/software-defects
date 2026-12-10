from ..snippet_loader import read_snippet

LESSON = {
    "slug": "resource-contention",
    "cwes": [
        {"id": "CWE-400", "name": "Uncontrolled Resource Consumption", "url": "https://cwe.mitre.org/data/definitions/400.html"},
        {"id": "CWE-770", "name": "Allocation of Resources Without Limits or Throttling", "url": "https://cwe.mitre.org/data/definitions/770.html"},
        {"id": "CWE-833", "name": "Deadlock", "url": "https://cwe.mitre.org/data/definitions/833.html"},
        {"id": "CWE-193", "name": "Off-by-one Error", "url": "https://cwe.mitre.org/data/definitions/193.html",
         "applies_when": "An admission check grants one reservation beyond pool capacity."},
    ],
    "name": "Resource Contention",
    "tagline": "the tragedy of the commons",
    "essence": "Independent actors each act in self-interest and exhaust a shared, finite resource.",
    "description": "Connections, threads, file handles, memory — finite pools drained by uncoordinated allocation. The computer's tragedy of the commons.",
    "examples": [
        {
            "title": "Connection-Pool Exhaustion",
            "intent": "A resource grabbed and never returned drains the pool until every request hangs.",
            "languages": [
                {"name": "Python", "slug": "python", "code": read_snippet("shared-state/resource-contention/connection-pool-exhaustion/example.py"),
                 "explanation": "Any early return or exception between acquire and release leaks the resource. A context manager makes release unconditional.",
                 "output": "leak: pool exhausted, every request blocks\nwith: connection returned, throughput stable"},
                {"name": "Java", "slug": "java", "code": read_snippet("shared-state/resource-contention/connection-pool-exhaustion/example.java"),
                 "explanation": "The manual close() runs only on the happy path. try-with-resources guarantees release on every path.",
                 "output": "manual close: leaked on every thrown query\ntry-with:     released on success and failure"},
            ],
        },
        {
            "title": "Unbounded Concurrency",
            "intent": "One worker per item looks elegant until a million items melt the machine.",
            "languages": [
                {"name": "Go", "slug": "go", "code": read_snippet("shared-state/resource-contention/unbounded-concurrency/example.go"),
                 "explanation": "Unbounded fan-out treats the scheduler and memory as infinite. A semaphore bounds the commons to a fair, fixed width.",
                 "output": "unbounded: memory spikes, scheduler thrashes\nsemaphore: steady 16-wide, predictable load"},
                {"name": "Python", "slug": "python", "code": read_snippet("shared-state/resource-contention/unbounded-concurrency/example.py"),
                 "explanation": "gather schedules everything immediately. Wrapping each call in a semaphore caps the in-flight set to a sustainable size.",
                 "output": "unbounded: 'too many open files', server 503s\nbounded:   20 at a time, steady and polite"},
            ],
        },
        {
            "title": "Last pool reservation",
            "intent": "An admission check grants one reservation beyond pool capacity.",
            "languages": [
                {"name": "Python", "slug": "python", "code": read_snippet("shared-state/resource-contention/last-pool-reservation/example.py"),
                 "explanation": "Each row shows the input, the faulty result, and the corrected result.",
                 "output": "1 True True\n2 True True\n3 True True\n4 True False"},
            ],
        },
    ],
}
