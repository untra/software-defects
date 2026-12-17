from ...snippet_loader import read_snippet

RECIPE = {
    "title": "Type Confusion / Bad Coercion",
    "slug": "type-confusion",
    "intent": "State mutated to a new type that the next reader does not expect.",
    "ingredients": ["this-mutation", "type-errors"],
    "cwes": [
        {"id": "CWE-471", "name": "Modification of Assumed-Immutable Data (MAID)", "url": "https://cwe.mitre.org/data/definitions/471.html", "role": "base", "from": "this-mutation"},
        {"id": "CWE-704", "name": "Incorrect Type Conversion or Cast", "url": "https://cwe.mitre.org/data/definitions/704.html", "role": "base", "from": "type-errors"},
        {"id": "CWE-843", "name": "Type Confusion", "url": "https://cwe.mitre.org/data/definitions/843.html", "role": "compound"},
    ],
    "languages": [
        {"name": "JavaScript", "slug": "javascript", "code": read_snippet("compound-defects/runtime-errors/type-confusion/example.js"),
         "explanation": "Mutating this.total to a string keeps the program running until something treats it as a number. The type drift and the crash are in different methods.",
         "output": "confused: total is a string; .toFixed is not a function\nstable:   total stays numeric"},
    ],
}
