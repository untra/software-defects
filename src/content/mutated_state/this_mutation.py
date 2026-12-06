from ..snippet_loader import read_snippet

LESSON = {
    "slug": "this-mutation",
    "cwes": [
        {"id": "CWE-374", "name": "Passing Mutable Objects to an Untrusted Method", "url": "https://cwe.mitre.org/data/definitions/374.html"},
        {"id": "CWE-375", "name": "Returning a Mutable Object to an Untrusted Caller", "url": "https://cwe.mitre.org/data/definitions/375.html"},
        {"id": "CWE-471", "name": "Modification of Assumed-Immutable Data (MAID)", "url": "https://cwe.mitre.org/data/definitions/471.html"},
    ],
    "name": "this Mutation",
    "tagline": "methods that rewrite the object they live on",
    "essence": "When a method mutates this, every caller is coupled to call order.",
    "description": "A method quietly rewrites the object it lives on \u2014 or loses its receiver entirely \u2014 so a later read sees a value nobody assigned on purpose.",
    "examples": [
        {
            "title": "Mutating this In Place",
            "intent": "A method quietly rewrites the object it lives on, so a later read sees a value nobody assigned on purpose.",
            "languages": [
                {"name": "JavaScript", "slug": "javascript", "code": read_snippet("mutated-state/this-mutation/mutating-this-in-place/example.js"),
                 "explanation": "Mutating this couples every caller to call order. Returning a fresh value makes the operation a pure function.",
                 "output": "mutating: order of add() calls changes shared state\npure:     each call is independent and replayable"},
                {"name": "Python", "slug": "python", "code": read_snippet("mutated-state/this-mutation/mutating-this-in-place/example.py"),
                 "explanation": "A frozen dataclass cannot be mutated, so bump() must hand back a new value. State changes become traceable.",
                 "output": "mutable: c.bump() changes c in place\nfrozen:  c2 = c.bump(); c is untouched"},
            ],
        },
        {
            "title": "Losing this in a Callback",
            "intent": "Pass a method as a callback and it forgets which object it belonged to.",
            "languages": [
                {"name": "JavaScript", "slug": "javascript", "code": read_snippet("mutated-state/this-mutation/losing-this-in-a-callback/example.js"),
                 "explanation": "A bare method reference loses its `this`. An arrow wrapper (or .bind(t)) preserves the receiver.",
                 "output": "bare:  this is undefined inside tick()\narrow: t.count increments as expected"},
                {"name": "Python", "slug": "python", "code": read_snippet("mutated-state/this-mutation/losing-this-in-a-callback/example.py"),
                 "explanation": "Python binds self when you access t.tick. Reaching through the class instead drops the receiver, mirroring the JS trap.",
                 "output": "bound:   t.count increments\nunbound: TypeError, no self supplied"},
            ],
        },
    ],
}
