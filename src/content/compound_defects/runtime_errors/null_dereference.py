from ...snippet_loader import read_snippet

RECIPE = {
    "title": "Null / Undefined Dereference",
    "slug": "null-dereference",
    "intent": "A function that sometimes returns nothing, used as if it always returns a value.",
    "ingredients": ["improper-initialization", "missing-undefined-returns"],
    "cwes": [
        {"id": "CWE-457", "name": "Use of Uninitialized Variable", "url": "https://cwe.mitre.org/data/definitions/457.html", "role": "base", "from": "improper-initialization"},
        {"id": "CWE-252", "name": "Unchecked Return Value", "url": "https://cwe.mitre.org/data/definitions/252.html", "role": "base", "from": "missing-undefined-returns"},
        {"id": "CWE-476", "name": "NULL Pointer Dereference", "url": "https://cwe.mitre.org/data/definitions/476.html", "role": "compound"},
        {"id": "CWE-690", "name": "Unchecked Return Value to NULL Pointer Dereference", "url": "https://cwe.mitre.org/data/definitions/690.html", "role": "compound"},
    ],
    "languages": [
        {"name": "JavaScript", "slug": "javascript", "code": read_snippet("compound-defects/runtime-errors/null-dereference/example.js"),
         "explanation": "The missing return path yields undefined; the caller assumes an object. The crash waits for an id that isn't there -- often a production-only input.",
         "output": "bad input: Cannot read properties of undefined (reading 'name')\nguarded:   '(unknown)'"},
    ],
}
