from ..snippet_loader import read_snippet

LESSON = {
    "slug": "type-errors",
    "cwes": [
        {"id": "CWE-843", "name": "Access of Resource Using Incompatible Type ('Type Confusion')", "url": "https://cwe.mitre.org/data/definitions/843.html"},
        {"id": "CWE-704", "name": "Incorrect Type Conversion or Cast", "url": "https://cwe.mitre.org/data/definitions/704.html"},
        {"id": "CWE-476", "name": "NULL Pointer Dereference", "url": "https://cwe.mitre.org/data/definitions/476.html"},
    ],
    "name": "Type Errors in Dynamic Languages",
    "tagline": "values that shape-shift under you",
    "essence": "A value's type is assumed, never checked, until an operator means something you didn't write.",
    "description": "Dynamic languages let any value flow anywhere; coercion and overloading turn + into concatenation and comparison into surprise. The mismatch hides until a specific input reaches a specific line.",
    "examples": [
        {
            "title": "Coercion Makes + Ambiguous",
            "intent": "Values shape-shift through coercion, so a + b means something different than you wrote.",
            "languages": [
                {"name": "JavaScript", "slug": "javascript", "code": read_snippet("unstructured-state/type-errors/coercion-makes-ambiguous/example.js"),
                 "explanation": "+ is overloaded for strings and numbers; the engine guesses. Parse input into a known type once, at the boundary.",
                 "output": "1 + '1' = '11'\n'1' - 1 = 0\nparsed:  Number('1') = 1 (validated)"},
                {"name": "Python", "slug": "python", "code": read_snippet("unstructured-state/type-errors/coercion-makes-ambiguous/example.py"),
                 "explanation": "Duck typing hides the mismatch until a specific input reaches a specific line. Coerce explicitly at the entry point.",
                 "output": "'3' * 3 = '333'\nsorted([1,'2',3]) -> TypeError\narea('2','3') = 6.0 (coerced)"},
                {"name": "Ruby", "slug": "ruby", "code": read_snippet("unstructured-state/type-errors/coercion-makes-ambiguous/example.rb"),
                 "explanation": "[] returns nil for a missing key; the error surfaces far from the cause. fetch forces a decision about absence.",
                 "output": "user[:age] + 1 -> NoMethodError on nil\nuser.fetch(:age, 0) + 1 -> 1"},
                {"name": "Bash", "slug": "bash", "code": read_snippet("unstructured-state/type-errors/coercion-makes-ambiguous/example.sh"),
                 "explanation": "An empty variable expands to nothing, turning a cleanup into a catastrophe. nounset and quoting are non-negotiable.",
                 "output": "unset DIR: rm -rf / (disaster)\nnounset:   'DIR must be set' -> script aborts"},
            ],
        },
        {
            "title": "Truthiness Is Not Absence",
            "intent": "Falsy values are not the same as missing values, but if (x) treats them identically.",
            "languages": [
                {"name": "JavaScript", "slug": "javascript", "code": read_snippet("unstructured-state/type-errors/truthiness-is-not-absence/example.js"),
                 "explanation": "!q lumps a legitimate 0 in with null. The nullish coalescing operator distinguishes 'absent' from 'zero'.",
                 "output": "setQuantity(0)  -> 1   (wrong)\nq ?? 1 for 0    -> 0   (right)"},
                {"name": "Python", "slug": "python", "code": read_snippet("unstructured-state/type-errors/truthiness-is-not-absence/example.py"),
                 "explanation": "n or 50 fires for 0, [], and '' too. 'is None' asks the question you actually meant.",
                 "output": "page_size(0) -> 50  (wrong)\nis None form -> 0  (right)"},
            ],
        },
    ],
}
