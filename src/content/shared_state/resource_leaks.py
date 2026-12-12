from ..snippet_loader import read_snippet

LESSON = {
    "slug": "resource-leaks",
    "cwes": [
        {"id": "CWE-404", "name": "Improper Resource Shutdown or Release", "url": "https://cwe.mitre.org/data/definitions/404.html"},
        {"id": "CWE-772", "name": "Missing Release of Resource after Effective Lifetime", "url": "https://cwe.mitre.org/data/definitions/772.html"},
        {"id": "CWE-401", "name": "Missing Release of Memory after Effective Lifetime", "url": "https://cwe.mitre.org/data/definitions/401.html"},
        {"id": "CWE-459", "name": "Incomplete Cleanup", "url": "https://cwe.mitre.org/data/definitions/459.html"},
        {"id": "CWE-775", "name": "Missing Release of File Descriptor or Handle after Effective Lifetime", "url": "https://cwe.mitre.org/data/definitions/775.html"},
    ],
    "name": "Resource Leaks & Improper Shutdown",
    "tagline": "opened, never closed",
    "essence": "A handle held past its lifetime — file, socket, connection, lock — is shared state nobody released; leaks accumulate until the system starves.",
    "description": "Every acquire needs a matching release. Forget it — or skip it on the error path — and file descriptors, connections, and memory pile up until the pool, the heap, or the OS limit runs out. The crash lands far from the leak, long after the request that caused it.",
    "examples": [
        {
            "title": "Opened, Never Closed",
            "intent": "A resource acquired in a loop and never released exhausts a finite pool.",
            "languages": [
                {"name": "Python", "slug": "python", "code": read_snippet("shared-state/resource-leaks/opened-never-closed/example.py"),
                 "explanation": "An acquire with no release drains the pool; once it's empty, every caller hangs. A with-block ties release to scope exit, including exceptions.",
                 "output": "leak: pool drains -> acquire() hangs\nwith: connection returned every iteration"},
                {"name": "Go", "slug": "go", "code": read_snippet("shared-state/resource-leaks/opened-never-closed/example.go"),
                 "explanation": "resp.Body holds an open socket/fd; without Close it leaks until the process hits its descriptor limit. defer pins the release to function exit.",
                 "output": "no close: fd leak -> too many open files\ndefer:    each body closed on return"},
            ],
        },
        {
            "title": "Cleanup Skipped on the Error Path",
            "intent": "An early return or exception jumps over the release, so the happy path closes but the failure path leaks.",
            "languages": [
                {"name": "Java", "slug": "java", "code": read_snippet("shared-state/resource-leaks/cleanup-skipped-on-the-error-path/example.java"),
                 "explanation": "A close() after the work only runs when the work succeeds; any throw leaks the handle. try-with-resources guarantees close on normal and exceptional exit.",
                 "output": "manual: parse() throws -> stream leaked\ntry-with: closed on success and on throw"},
                {"name": "C", "slug": "c", "code": read_snippet("shared-state/resource-leaks/cleanup-skipped-on-the-error-path/example.c"),
                 "explanation": "Each early return must remember to free everything acquired so far — easy to miss. A single cleanup label centralizes release so no exit path can skip it.",
                 "output": "early return: f and buf leaked on error\ngoto out:   every exit frees both"},
            ],
        },
    ],
}
