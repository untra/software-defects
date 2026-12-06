from ...snippet_loader import read_snippet

RECIPE = {
    "title": "Unchecked Sentinel Corrupts a Shared Record",
    "slug": "unchecked-sentinel-corruption",
    "intent": "A 'not found' sentinel return used unchecked as a write offset writes past the start of a shared file -- the same unchecked-return defect that elsewhere becomes the CWE-690 null dereference.",
    "ingredients": ["missing-undefined-returns", "file-network-access"],
    "cwes": [
        {"id": "CWE-252", "name": "Unchecked Return Value", "url": "https://cwe.mitre.org/data/definitions/252.html", "role": "base", "from": "missing-undefined-returns"},
        {"id": "CWE-787", "name": "Out-of-bounds Write", "url": "https://cwe.mitre.org/data/definitions/787.html", "role": "compound"},
    ],
    "languages": [
        {"name": "C", "slug": "c", "code": read_snippet("compound-defects/data-corruption/unchecked-sentinel-corruption/example.c"),
         "explanation": "index_of() signals 'not found' with -1, but the caller never checks it; using -1 as a record offset writes past the start of the shared file, corrupting it for every later reader. The same unchecked-return defect becomes a null dereference in the CWE-690 chain (Runtime Errors) and a bad write here. Check the sentinel before trusting it.",
         "output": "unchecked: a -1 'not found' used as offset -> shared file corrupted\nright: sentinel checked -> no blind write; the record stays intact"},
    ],
}
