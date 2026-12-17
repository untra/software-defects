from ...snippet_loader import read_snippet

RECIPE = {
    "title": "Aliased-Default Type Confusion",
    "slug": "aliased-default-type-confusion",
    "intent": "A function's mutable default is shared across calls; one caller seeds it with a wrong-typed value, and a later caller crashes operating on it.",
    "ingredients": ["aliasing-mutable-defaults", "type-errors"],
    "cwes": [
        {"id": "CWE-704", "name": "Incorrect Type Conversion or Cast", "url": "https://cwe.mitre.org/data/definitions/704.html", "role": "base", "from": "type-errors"},
        {"id": "CWE-471", "name": "Modification of Assumed-Immutable Data (MAID)", "url": "https://cwe.mitre.org/data/definitions/471.html", "role": "base", "from": "aliasing-mutable-defaults"},
        {"id": "CWE-843", "name": "Access of Resource Using Incompatible Type ('Type Confusion')", "url": "https://cwe.mitre.org/data/definitions/843.html", "role": "compound"},
    ],
    "languages": [
        {"name": "Python", "slug": "python", "code": read_snippet("compound-defects/runtime-errors/aliased-default-type-confusion/example.py"),
         "explanation": "The default list is created once and aliased by every call, so values -- and their types -- leak between callers. One caller appending a string poisons the shared default; a later caller's sum() hits incompatible types, a crash with no obvious owner. Default to None and build a fresh container inside.",
         "output": "shared: TypeError in a caller that never touched a string\nright: each call owns its list; types stay local"},
    ],
}
