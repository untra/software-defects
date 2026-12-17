from ...snippet_loader import read_snippet

RECIPE = {
    "title": "Off-by-One Index Crash",
    "slug": "off-by-one-crash",
    "intent": "A counter advanced one step too far indexes past the end of the array.",
    "ingredients": ["increment-decrement-operators", "index-out-of-bounds"],
    "cwes": [
        {"id": "CWE-129", "name": "Improper Validation of Array Index", "url": "https://cwe.mitre.org/data/definitions/129.html", "role": "base", "from": "index-out-of-bounds"},
        {"id": "CWE-193", "name": "Off-by-one Error", "url": "https://cwe.mitre.org/data/definitions/193.html", "role": "base", "from": "increment-decrement-operators"},
        {"id": "CWE-125", "name": "Out-of-bounds Read", "url": "https://cwe.mitre.org/data/definitions/125.html", "role": "compound"},
        {"id": "CWE-787", "name": "Out-of-bounds Write", "url": "https://cwe.mitre.org/data/definitions/787.html", "role": "compound"},
    ],
    "languages": [
        {"name": "Python", "slug": "python", "code": read_snippet("compound-defects/runtime-errors/off-by-one-crash/example.py"),
         "explanation": "An off-by-one in the loop bound (<= instead of <) pushes the index one past the array. In Python it is an IndexError; in C the same slip is an out-of-bounds read or write. It survives every test whose input length never reached the last step.",
         "output": "bug:   IndexError: list index out of range on the final element\nright: every row processed; no manual index to overshoot"},
    ],
}
