from ...snippet_loader import read_snippet

RECIPE = {
    "title": "Deserialized Type Confusion Crash",
    "slug": "deserialized-type-confusion",
    "intent": "A payload reconstructs an object of an unexpected shape; the code mutates it as the type it assumed, and crashes on the first attribute that isn't there.",
    "ingredients": ["insecure-deserialization", "this-mutation"],
    "cwes": [
        {"id": "CWE-471", "name": "Modification of Assumed-Immutable Data (MAID)", "url": "https://cwe.mitre.org/data/definitions/471.html", "role": "base", "from": "this-mutation"},
        {"id": "CWE-502", "name": "Deserialization of Untrusted Data", "url": "https://cwe.mitre.org/data/definitions/502.html", "role": "base", "from": "insecure-deserialization"},
        {"id": "CWE-704", "name": "Incorrect Type Conversion or Cast", "url": "https://cwe.mitre.org/data/definitions/704.html", "role": "compound"},
        {"id": "CWE-843", "name": "Access of Resource Using Incompatible Type ('Type Confusion')", "url": "https://cwe.mitre.org/data/definitions/843.html", "role": "compound"},
    ],
    "languages": [
        {"name": "Python", "slug": "python", "code": read_snippet("compound-defects/runtime-errors/deserialized-type-confusion/example.py"),
         "explanation": "json.loads returns whatever the payload encodes; treating it as a dict and mutating it crashes the moment a client sends a list or scalar. Parse the untrusted bytes into a known type at the boundary (parse, don't validate) so the rest of the code operates on a shape it can trust.",
         "output": "trusting: TypeError: 'list' object does not support item assignment\nright: shape validated at the edge; a bad payload fails with a clear 400"},
    ],
}
