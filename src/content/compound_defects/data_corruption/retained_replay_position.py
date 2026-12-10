from ...snippet_loader import read_snippet

RECIPE = {
    "title": "Reusing a Parse Counter Duplicates Replayed Flags",
    "slug": "retained-replay-position",
    "intent": "The helper from Mutating Your Arguments advances a caller-owned position. When a child parse inherits its ancestor's position map, the ledger accepts the replay as new input and appends the same values again.",
    "ingredients": ["cross-boundary-state-exposure", "lack-of-input-validation"],
    "cwes": [
        {"id": "CWE-20", "name": "Improper Input Validation", "url": "https://cwe.mitre.org/data/definitions/20.html", "role": "base", "from": "lack-of-input-validation"},
        {"id": "CWE-682", "name": "Incorrect Calculation", "url": "https://cwe.mitre.org/data/definitions/682.html", "role": "compound"},
    ],
    "languages": [
        {"name": "Go", "slug": "go", "code": read_snippet("compound-defects/data-corruption/retained-replay-position/example.go"),
         "explanation": "Create a fresh position map per parse. Keep the applied prefix on the run.",
         "output": "retained: a,b,a,b,c\nper parse: a,b,c"},
        {"name": "Python", "slug": "python", "code": read_snippet("compound-defects/data-corruption/retained-replay-position/example.py"),
         "explanation": "Create a fresh position map per parse. Keep the applied prefix on the run.",
         "output": "retained: a,b,a,b,c\nper parse: a,b,c"},
        {"name": "TypeScript", "slug": "typescript", "code": read_snippet("compound-defects/data-corruption/retained-replay-position/example.ts"),
         "explanation": "Create a fresh position map per parse. Keep the applied prefix on the run.",
         "output": "retained: a,b,a,b,c\nper parse: a,b,c"},
        {"name": "JavaScript", "slug": "javascript", "code": read_snippet("compound-defects/data-corruption/retained-replay-position/example.js"),
         "explanation": "Create a fresh position map per parse. Keep the applied prefix on the run.",
         "output": "retained: a,b,a,b,c\nper parse: a,b,c"},
        {"name": "Rust", "slug": "rust", "code": read_snippet("compound-defects/data-corruption/retained-replay-position/example.rs"),
         "explanation": "Create a fresh position map per parse. Keep the applied prefix on the run.",
         "output": "retained: a,b,a,b,c\nper parse: a,b,c"},
    ],
}
