from ..snippet_loader import read_snippet

LESSON = {
    "slug": "file-network-access",
    "cwes": [
        {"id": "CWE-22", "name": "Improper Limitation of a Pathname to a Restricted Directory ('Path Traversal')", "url": "https://cwe.mitre.org/data/definitions/22.html"},
        {"id": "CWE-367", "name": "Time-of-check Time-of-use (TOCTOU) Race Condition", "url": "https://cwe.mitre.org/data/definitions/367.html"},
        {"id": "CWE-73", "name": "External Control of File Name or Path", "url": "https://cwe.mitre.org/data/definitions/73.html"},
    ],
    "name": "File & Network Access",
    "tagline": "the world between processes is unreliable",
    "essence": "Disk and network calls fail partway, arrive twice, or never arrive at all.",
    "description": "TOCTOU file races, partial writes, dropped packets, and retries without idempotency — the failures the Fallacies of Distributed Computing warn about.",
    "examples": [
        {
            "title": "TOCTOU File Race",
            "intent": "Checking then using a path leaves a gap where the file can change underneath you.",
            "languages": [
                {"name": "Python", "slug": "python", "code": read_snippet("shared-state/file-network-access/toctou-file-race/example.py"),
                 "explanation": "Between exists() and open() the path can be replaced (a symlink swap). Opening directly collapses check and use into one atomic operation.",
                 "output": "check-then-open: races, symlink swaps, surprises\ntry/except:     one atomic syscall, no gap"},
                {"name": "Bash", "slug": "bash", "code": read_snippet("shared-state/file-network-access/toctou-file-race/example.sh"),
                 "explanation": "The [ -f ] test and the rm are two steps with a gap between them. rm -f is a single idempotent action that doesn't care about the race.",
                 "output": "[ -f ] then rm: window for a swap\nrm -f:         atomic, idempotent"},
            ],
        },
        {
            "title": "Retry & Timeout",
            "intent": "A timed-out call may have already succeeded; a call with no deadline can hang forever.",
            "languages": [
                {"name": "Python", "slug": "python", "code": read_snippet("shared-state/file-network-access/retry-timeout/example.py"),
                 "explanation": "A timeout means 'unknown', not 'failed'. Retrying a non-idempotent call can double it; an idempotency key lets the server collapse retries to one effect.",
                 "output": "blind retry: a timed-out success is charged again\nidem key:    server collapses retries to one charge"},
                {"name": "Go", "slug": "go", "code": read_snippet("shared-state/file-network-access/retry-timeout/example.go"),
                 "explanation": "Without a deadline, one slow peer ties up a connection (and a goroutine) forever. A context timeout fails fast and frees the resource.",
                 "output": "no timeout: one slow peer exhausts the pool\nwith ctx:   fails fast at 2s, resources freed"},
            ],
        },
    ],
}
