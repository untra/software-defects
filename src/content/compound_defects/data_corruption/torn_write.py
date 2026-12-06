from ...snippet_loader import read_snippet

RECIPE = {
    "title": "Torn Write / Lost-Update Corruption",
    "slug": "torn-write",
    "intent": "Two threads write one shared buffer at an unvalidated offset with no lock; their writes overlap and run past the end, leaving permanent corruption no single thread would produce.",
    "ingredients": ["race-conditions", "lack-of-input-validation"],
    "cwes": [
        {"id": "CWE-366", "name": "Race Condition within a Thread", "url": "https://cwe.mitre.org/data/definitions/366.html", "role": "base", "from": "race-conditions"},
        {"id": "CWE-20", "name": "Improper Input Validation", "url": "https://cwe.mitre.org/data/definitions/20.html", "role": "base", "from": "lack-of-input-validation"},
        {"id": "CWE-787", "name": "Out-of-bounds Write", "url": "https://cwe.mitre.org/data/definitions/787.html", "role": "compound"},
    ],
    "languages": [
        {"name": "C", "slug": "c", "code": read_snippet("compound-defects/data-corruption/torn-write/example.c"),
         "explanation": "An unvalidated offset plus no synchronization lets two writers interleave on one buffer; their writes overlap and spill past the end, leaving the shared buffer corrupted in a way no single thread would reach. Validate the bounds and serialize the writers.",
         "output": "race: concurrent unchecked writes overlap -> buffer corrupted (intermittent)\nright: bounds checked + writes serialized -> every write lands intact"},
    ],
}
