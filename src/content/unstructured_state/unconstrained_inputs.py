from ..snippet_loader import read_snippet

LESSON = {
    "slug": "unconstrained-inputs",
    "cwes": [
        {"id": "CWE-1333", "name": "Inefficient Regular Expression Complexity", "url": "https://cwe.mitre.org/data/definitions/1333.html"},
        {"id": "CWE-400", "name": "Uncontrolled Resource Consumption", "url": "https://cwe.mitre.org/data/definitions/400.html"},
        {"id": "CWE-190", "name": "Integer Overflow or Wraparound", "url": "https://cwe.mitre.org/data/definitions/190.html"},
        {"id": "CWE-193", "name": "Off-by-one Error", "url": "https://cwe.mitre.org/data/definitions/193.html",
         "applies_when": "The size check rejects a batch exactly at the permitted maximum."},
    ],
    "name": "Unconstrained Inputs",
    "tagline": "input with no bounds on size or range",
    "essence": "Nothing limits how big, how long, or how extreme an input can be \u2014 so something downstream pays for it.",
    "description": "Validation that checks type but not magnitude. An input with no upper bound on length, size, or value becomes unbounded memory, catastrophic backtracking, integer overflow, or a denial of service. Constrain the range, not just the shape.",
    "examples": [
        {
            "title": "No Bound on Size",
            "intent": "An input with no maximum length is a denial-of-service waiting for a big enough request.",
            "languages": [
                {"name": "JavaScript", "slug": "javascript", "code": read_snippet("unstructured-state/unconstrained-inputs/no-bound-on-size/example.js"),
                 "explanation": "Nested quantifiers make match time exponential in input length. Capping length (and avoiding the pattern) keeps one request from freezing the server.",
                 "output": "unbounded: one request pins the CPU at 100%\nbounded:   rejected at 256 chars, linear match"},
                {"name": "Python", "slug": "python", "code": read_snippet("unstructured-state/unconstrained-inputs/no-bound-on-size/example.py"),
                 "explanation": "An unconstrained read trusts the client to be reasonable. A hard cap turns a memory-exhaustion attack into a clean rejection.",
                 "output": "unbounded: OOM kill under a large upload\nbounded:   'payload too large' at 5MB"},
            ],
        },
        {
            "title": "No Bound on Range",
            "intent": "A number that type-checks can still be negative, zero, or astronomically large.",
            "languages": [
                {"name": "Python", "slug": "python", "code": read_snippet("unstructured-state/unconstrained-inputs/no-bound-on-range/example.py"),
                 "explanation": "Type checking proved limit is an integer; it never proved limit is sane. Clamp to a valid range before use.",
                 "output": "limit=-1:  drops a row, no error\nclamped:   limit forced into 1..100"},
                {"name": "Go", "slug": "go", "code": read_snippet("unstructured-state/unconstrained-inputs/no-bound-on-range/example.go"),
                 "explanation": "make() with a hostile size panics or exhausts memory. A range check is the difference between a rejected request and a crashed process.",
                 "output": "unchecked: panic: makeslice: len out of range\nchecked:   error('count out of range: -1')"},
            ],
        },
        {
            "title": "Inclusive batch limit",
            "intent": "The size check rejects a batch exactly at the permitted maximum.",
            "languages": [
                {"name": "Python", "slug": "python", "code": read_snippet("unstructured-state/unconstrained-inputs/inclusive-batch-limit/example.py"),
                 "explanation": "Each row shows the input, the faulty result, and the corrected result.",
                 "output": "2 False False\n3 True False\n4 True True"},
            ],
        },
    ],
}
