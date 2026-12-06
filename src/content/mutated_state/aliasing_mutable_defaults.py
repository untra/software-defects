from ..snippet_loader import read_snippet

LESSON = {
    "slug": "aliasing-mutable-defaults",
    "cwes": [
        {"id": "CWE-374", "name": "Passing Mutable Objects to an Untrusted Method", "url": "https://cwe.mitre.org/data/definitions/374.html"},
        {"id": "CWE-375", "name": "Returning a Mutable Object to an Untrusted Caller", "url": "https://cwe.mitre.org/data/definitions/375.html"},
        {"id": "CWE-471", "name": "Modification of Assumed-Immutable Data (MAID)", "url": "https://cwe.mitre.org/data/definitions/471.html"},
    ],
    "name": "Aliasing & Mutable Defaults",
    "tagline": "two names for one value that changes under both",
    "essence": "When two references share one mutable value, a write through either is a surprise to the other.",
    "description": "A default created once and shared across calls, or two variables bound to the same object: mutate through one name and every other name sees it, because they were never separate values.",
    "examples": [
        {
            "title": "Shared Mutable Defaults",
            "intent": "A default value created once at definition time is silently shared across every call.",
            "languages": [
                {"name": "Python", "slug": "python", "code": read_snippet("mutated-state/aliasing-mutable-defaults/shared-mutable-defaults/example.py"),
                 "explanation": "Default arguments are evaluated once at definition time. The mutable list leaks state between unrelated calls.",
                 "output": "trap:  append(1)->[1], append(2)->[1, 2]\nright: append(1)->[1], append(2)->[2]"},
                {"name": "JavaScript", "slug": "javascript", "code": read_snippet("mutated-state/aliasing-mutable-defaults/shared-mutable-defaults/example.js"),
                 "explanation": "A shared default object accumulates state between unrelated calls. Default to a sentinel and allocate a fresh value inside.",
                 "output": "shared: { a: true, b: true }\nfresh:  { a: true }, { b: true }"},
            ],
        },
        {
            "title": "Reference Aliasing",
            "intent": "Two names bound to one object are not two values -- a write through one is visible through the other.",
            "languages": [
                {"name": "Python", "slug": "python", "code": read_snippet("mutated-state/aliasing-mutable-defaults/reference-aliasing/example.py"),
                 "explanation": "Assignment binds a new name to the same object. Mutating through either name mutates the one shared list.",
                 "output": "alias: a == [1, 2, 3, 4]\ncopy:  a == [1, 2, 3]"},
                {"name": "Go", "slug": "go", "code": read_snippet("mutated-state/aliasing-mutable-defaults/reference-aliasing/example.go"),
                 "explanation": "A re-slice points at the same backing array, so append can write through the alias until the array has to grow.",
                 "output": "alias: a == [1 2 99]\ncopy:  a == [1 2 3]"},
            ],
        },
    ],
}
