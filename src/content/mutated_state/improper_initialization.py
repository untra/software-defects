from ..snippet_loader import read_snippet

LESSON = {
    "slug": "improper-initialization",
    "cwes": [
        {"id": "CWE-665", "name": "Improper Initialization", "url": "https://cwe.mitre.org/data/definitions/665.html"},
        {"id": "CWE-457", "name": "Use of Uninitialized Variable", "url": "https://cwe.mitre.org/data/definitions/457.html"},
        {"id": "CWE-456", "name": "Missing Initialization of a Variable", "url": "https://cwe.mitre.org/data/definitions/456.html"},
        {"id": "CWE-908", "name": "Use of Uninitialized Resource", "url": "https://cwe.mitre.org/data/definitions/908.html"},
        {"id": "CWE-1188", "name": "Insecure Default Initialization of Resource", "url": "https://cwe.mitre.org/data/definitions/1188.html"},
    ],
    "name": "Improper Initialization",
    "tagline": "read before it was ever written",
    "essence": "The first state transition \u2014 undefined to defined \u2014 is the purest mutated-state bug: use a value before it exists and every later read inherits garbage.",
    "description": "A binding read before it is assigned, a field a constructor forgot, a resource left at its default: the undefined \u2192 defined transition is where state begins, and skipping it makes illegal states representable from the very first line.",
    "examples": [
        {
            "title": "Used Before Assigned",
            "intent": "A variable or field read before anything wrote to it hands back whatever was already there.",
            "languages": [
                {"name": "C", "slug": "c", "code": read_snippet("mutated-state/improper-initialization/used-before-assigned/example.c"),
                 "explanation": "An uninitialized automatic variable holds whatever bytes were on the stack. Reading it is undefined behavior; initialize at declaration so the starting state is real.",
                 "output": "uninit: sum += i over garbage -> nonsense\ninit:   sum starts at 0 -> 45"},
                {"name": "Go", "slug": "go", "code": read_snippet("mutated-state/improper-initialization/used-before-assigned/example.go"),
                 "explanation": "Go zero-values everything, but a map's zero value is nil and only readable. You must make() it before writing, or the first assignment panics.",
                 "output": "nil map:  counts[\"a\"]++ -> panic\nmade map: counts[\"a\"]++ -> 1"},
            ],
        },
        {
            "title": "Insecure Default Initialization",
            "intent": "A field left at a permissive default \u2014 or a constructor that skips it \u2014 is a security hole, not just a bug.",
            "languages": [
                {"name": "Python", "slug": "python", "code": read_snippet("mutated-state/improper-initialization/insecure-default-initialization/example.py"),
                 "explanation": "A field the constructor forgets is either a crash or, with a permissive fallback, an open door. Initialize every field \u2014 and make the default the safe one.",
                 "output": "missing: self.is_admin -> AttributeError / unsafe\ndefault: is_admin = False -> deny by default"},
                {"name": "JavaScript", "slug": "javascript", "code": read_snippet("mutated-state/improper-initialization/insecure-default-initialization/example.js"),
                 "explanation": "Letting a partially-initialized object escape (saved, passed, returned) exposes the undefined window. Construct the complete value first, then release it.",
                 "output": "leaked: save() sees role === undefined\nwhole:  object is complete before it escapes"},
            ],
        },
    ],
}
