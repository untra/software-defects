from ...snippet_loader import read_snippet

RECIPE = {
    "title": "Integer Overflow Sizes a Buffer Too Small",
    "slug": "integer-overflow-buffer",
    "intent": "A size computed by multiplying or incrementing wraps past the integer max to a tiny value; the allocation looks fine, then an in-range-looking index writes off the end.",
    "ingredients": ["increment-decrement-operators", "index-out-of-bounds"],
    "cwes": [
        {"id": "CWE-129", "name": "Improper Validation of Array Index", "url": "https://cwe.mitre.org/data/definitions/129.html", "role": "base", "from": "index-out-of-bounds"},
        {"id": "CWE-190", "name": "Integer Overflow or Wraparound", "url": "https://cwe.mitre.org/data/definitions/190.html", "role": "base", "from": "increment-decrement-operators"},
        {"id": "CWE-680", "name": "Integer Overflow to Buffer Overflow", "url": "https://cwe.mitre.org/data/definitions/680.html", "role": "compound"},
        {"id": "CWE-787", "name": "Out-of-bounds Write", "url": "https://cwe.mitre.org/data/definitions/787.html", "role": "compound"},
    ],
    "languages": [
        {"name": "C", "slug": "c", "code": read_snippet("compound-defects/runtime-errors/integer-overflow-buffer/example.c"),
         "explanation": "Multiplying two attacker-influenced sizes overflows the integer and wraps to a small value (CWE-190); malloc honors the small size, but the copy loop runs to the true count*width and writes past the buffer -- the named chain CWE-680 'Integer Overflow to Buffer Overflow', ending in an out-of-bounds write. Check count > SIZE_MAX/width (or use a checked multiply) before allocating.",
         "output": "overflow: malloc(small) then a full-length copy -> heap corruption\nright: oversized request rejected; no wrap, no overflow"},
    ],
}
