from ..snippet_loader import read_snippet

LESSON = {
    "slug": "macro-mixin-misuse",
    "cwes": [
        {"id": "CWE-783", "name": "Operator Precedence Logic Error", "url": "https://cwe.mitre.org/data/definitions/783.html"},
        {"id": "CWE-682", "name": "Incorrect Calculation", "url": "https://cwe.mitre.org/data/definitions/682.html"},
    ],
    "name": "Macro & Mixin Misuse",
    "tagline": "code that rewrites code, out of sight",
    "essence": "Metaprogramming expands or mixes behavior the reader never sees.",
    "description": "Textual macros and order-dependent mixins inject behavior at a distance, so what runs is not what the call site appears to say.",
    "examples": [
        {
            "title": "Unhygienic Macros",
            "intent": "A textual macro substitutes without parentheses or types, so it expands into something you did not write.",
            "languages": [
                {"name": "C", "slug": "c", "code": read_snippet("mutated-state/macro-mixin-misuse/unhygienic-macros/example.c"),
                 "explanation": "Macros are textual substitution with no type checking and no scope. An inline function gives the same speed with none of the traps.",
                 "output": "macro: SQUARE(1+2) = 5  (surprise)\nfunc:  square(1+2) = 9"},
                {"name": "JavaScript", "slug": "javascript", "code": read_snippet("mutated-state/macro-mixin-misuse/unhygienic-macros/example.js"),
                 "explanation": "Object.assign mutates its target and the impure Date.now() hides inside the mixin. Composition keeps state explicit.",
                 "output": "mixin: original object is mutated; time hidden inside\npure:  caller supplies `now`; original untouched"},
            ],
        },
        {
            "title": "Clobbered by Mixin Order",
            "intent": "Two mixins define the same member, so which one wins depends only on the order they were applied.",
            "languages": [
                {"name": "JavaScript", "slug": "javascript", "code": read_snippet("mutated-state/macro-mixin-misuse/clobbered-by-mixin-order/example.js"),
                 "explanation": "Object.assign copies left to right, so a later mixin overwrites an earlier method with no warning.",
                 "output": "mixed:  save() -> 'audit-log' (json lost)\nexplicit: saveJson() and audit() both reachable"},
                {"name": "Python", "slug": "python", "code": read_snippet("mutated-state/macro-mixin-misuse/clobbered-by-mixin-order/example.py"),
                 "explanation": "Python's MRO picks the first matching method; without super() chaining, later mixins are silently skipped.",
                 "output": "naive: log == ['A']  (B skipped)\nsuper: log == ['B', 'A']  (both run)"},
            ],
        },
    ],
}
