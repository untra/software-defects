from ...snippet_loader import read_snippet

RECIPE = {
    "title": "Unexpected-Type Element in a Heterogeneous Collection",
    "slug": "unexpected-type-element",
    "intent": "A collection assumed to hold one shape gains an element of another type -- directly or because a method mutated one item -- and the consumer crashes when it reaches the odd one.",
    "ingredients": ["this-mutation", "duck-typing-without-contracts"],
    "cwes": [
        {"id": "CWE-471", "name": "Modification of Assumed-Immutable Data (MAID)", "url": "https://cwe.mitre.org/data/definitions/471.html", "role": "base", "from": "this-mutation"},
        {"id": "CWE-1287", "name": "Improper Validation of Specified Type of Input", "url": "https://cwe.mitre.org/data/definitions/1287.html", "role": "base", "from": "duck-typing-without-contracts"},
        {"id": "CWE-241", "name": "Improper Handling of Unexpected Data Type", "url": "https://cwe.mitre.org/data/definitions/241.html", "role": "compound"},
    ],
    "languages": [
        {"name": "Python", "slug": "python", "code": read_snippet("compound-defects/runtime-errors/unexpected-type-element/example.py"),
         "explanation": "Duck typing with no element contract (CWE-1287) lets a wrong-typed item slip into a collection the consumer treats as uniform; the code then mishandles the unexpected type (CWE-241) and crashes on the one odd element -- a shape failure, not arithmetic or timing. Validate or coerce each element where it enters, so the collection's type is an invariant.",
         "output": "mixed: TypeError: can't multiply sequence by non-int (one bad row)\nright: each element parsed at entry -> the collection stays homogeneous"},
    ],
}
