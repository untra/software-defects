from ..snippet_loader import read_snippet

LESSON = {
    "slug": "missing-undefined-returns",
    "cwes": [
        {"id": "CWE-252", "name": "Unchecked Return Value", "url": "https://cwe.mitre.org/data/definitions/252.html"},
        {"id": "CWE-394", "name": "Unexpected Status Code or Return Value", "url": "https://cwe.mitre.org/data/definitions/394.html"},
        {"id": "CWE-476", "name": "NULL Pointer Dereference", "url": "https://cwe.mitre.org/data/definitions/476.html"},
    ],
    "name": "Missing & Undefined Returns",
    "tagline": "functions that quietly return nothing",
    "essence": "A code path falls off the end, and 'nothing' silently becomes a value.",
    "description": "Some path through the function never hits a return, or returns null / undefined / None, and the caller treats that absence as data. Strongly typed languages drag this from a downstream mystery to a compile-time error.",
    "examples": [
        {
            "title": "The Same Bug, Solved by Types",
            "intent": "Strongly typed languages move the unstructured-state failure from runtime to compile time, where it's cheap.",
            "languages": [
                {"name": "TypeScript", "slug": "typescript", "code": read_snippet("unstructured-state/missing-undefined-returns/the-same-bug-solved-by-types/example.ts"),
                 "explanation": "The optional field can't be used until you account for undefined. The bug never reaches production.",
                 "output": "without guard: TS2532 at compile time\nwith ??:       compiles, handles missing age"},
                {"name": "Go", "slug": "go", "code": read_snippet("unstructured-state/missing-undefined-returns/the-same-bug-solved-by-types/example.go"),
                 "explanation": "Returning (value, error) makes the failure path part of the signature. Linters flag an ignored err.",
                 "output": "current(5, 0) -> 0, error('resistance is zero')\nerr is checked before i is used"},
                {"name": "Kotlin", "slug": "kotlin", "code": read_snippet("unstructured-state/missing-undefined-returns/the-same-bug-solved-by-types/example.kt"),
                 "explanation": "String and String? are different types. You cannot pass a nullable where a non-null is required without handling it.",
                 "output": "greet(maybe):       compile error\ngreet(maybe ?: ...): 'Hi, stranger'"},
                {"name": "Rust", "slug": "rust", "code": read_snippet("unstructured-state/missing-undefined-returns/the-same-bug-solved-by-types/example.rs"),
                 "explanation": "Option<T> makes 'nothing' a value the type system tracks. The match must cover None or it won't compile.",
                 "output": "first_word(\"\") -> None\nmatch is exhaustive: '(empty input)'"},
            ],
        },
        {
            "title": "The Function That Forgets to Return",
            "intent": "A branch with no return doesn't error; it hands back undefined / None and the caller runs with it.",
            "languages": [
                {"name": "JavaScript", "slug": "javascript", "code": read_snippet("unstructured-state/missing-undefined-returns/the-function-that-forgets-to-return/example.js"),
                 "explanation": "A missing return is undefined, and arithmetic on undefined is NaN: a wrong number with no stack trace.",
                 "output": "guest: 1 - undefined -> NaN\nfixed: 1 - 0 -> 1"},
                {"name": "Python", "slug": "python", "code": read_snippet("unstructured-state/missing-undefined-returns/the-function-that-forgets-to-return/example.py"),
                 "explanation": "Python returns None when execution falls off the end. The caller crashes later, far from the function that 'forgot'.",
                 "output": "no admin: None -> AttributeError downstream\nexplicit: caller checks for None first"},
            ],
        },
    ],
}
