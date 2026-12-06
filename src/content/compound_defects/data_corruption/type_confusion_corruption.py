from ...snippet_loader import read_snippet

RECIPE = {
    "title": "Type-Confusion Memory Corruption",
    "slug": "type-confusion-corruption",
    "intent": "A value read as one type but used as another writes through a bad pointer, corrupting whatever shared memory sits at that address.",
    "ingredients": ["type-errors", "pointer-mismanagement"],
    "cwes": [
        {"id": "CWE-787", "name": "Out-of-bounds Write", "url": "https://cwe.mitre.org/data/definitions/787.html", "role": "base", "from": "pointer-mismanagement"},
        {"id": "CWE-843", "name": "Access of Resource Using Incompatible Type ('Type Confusion')", "url": "https://cwe.mitre.org/data/definitions/843.html", "role": "base", "from": "type-errors"},
        {"id": "CWE-119", "name": "Improper Restriction of Operations within the Bounds of a Memory Buffer", "url": "https://cwe.mitre.org/data/definitions/119.html", "role": "compound"},
    ],
    "languages": [
        {"name": "C", "slug": "c", "code": read_snippet("compound-defects/data-corruption/type-confusion-corruption/example.c"),
         "explanation": "Treating an integer id as a pointer is an incompatible-type access (CWE-843); the write through it lands at an out-of-bounds address, silently corrupting objects other code later reads. Keep the types separate and resolve the id to a checked object before any write.",
         "output": "confusion: bytes written to a wild address -- adjacent state corrupted\nright: id resolved to a bounds-checked object; the write stays in bounds"},
    ],
}
