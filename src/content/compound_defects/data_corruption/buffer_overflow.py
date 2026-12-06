from ...snippet_loader import read_snippet

RECIPE = {
    "title": "Buffer Overflow (Out-of-Bounds Write)",
    "slug": "buffer-overflow",
    "intent": "An unchecked length writes past the buffer into adjacent, shared memory.",
    "ingredients": ["pointer-mismanagement", "index-out-of-bounds"],
    "cwes": [
        {"id": "CWE-120", "name": "Buffer Copy without Checking Size of Input ('Classic Buffer Overflow')", "url": "https://cwe.mitre.org/data/definitions/120.html", "role": "base", "from": "index-out-of-bounds"},
        {"id": "CWE-787", "name": "Out-of-bounds Write", "url": "https://cwe.mitre.org/data/definitions/787.html", "role": "compound"},
    ],
    "languages": [
        {"name": "C", "slug": "c", "code": read_snippet("compound-defects/data-corruption/buffer-overflow/example.c"),
         "explanation": "The missing bounds check (unstructured) plus a raw pointer write (shared memory) corrupts whatever sits past the buffer -- often the return address.",
         "output": "overflow: corrupts the return address; crash or code exec\nbounded:  safely truncated, memory intact"},
    ],
}
