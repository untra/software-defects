from ...snippet_loader import read_snippet

RECIPE = {
    "title": "NaN / Infinity Poisons a Consumer",
    "slug": "nan-poisons-consumer",
    "intent": "Float math yields NaN or Infinity, which crashes the first consumer that needs a finite number.",
    "ingredients": ["time-money-entropy", "lack-of-input-validation"],
    "cwes": [
        {"id": "CWE-20", "name": "Improper Input Validation", "url": "https://cwe.mitre.org/data/definitions/20.html", "role": "base", "from": "lack-of-input-validation"},
        {"id": "CWE-682", "name": "Incorrect Calculation", "url": "https://cwe.mitre.org/data/definitions/682.html", "role": "base", "from": "time-money-entropy"},
        {"id": "CWE-754", "name": "Improper Check for Unusual or Exceptional Conditions", "url": "https://cwe.mitre.org/data/definitions/754.html", "role": "compound"},
    ],
    "languages": [
        {"name": "Python", "slug": "python", "code": read_snippet("compound-defects/runtime-errors/nan-poisons-consumer/example.py"),
         "explanation": "Float division silently produces inf or nan; nothing flags it until a consumer that needs a finite integer chokes. int(inf) raises OverflowError and int(nan) raises ValueError -- a crash whose root is the unchecked numeric domain, seen first on production data.",
         "output": "bad:   OverflowError / ValueError converting inf or nan to int\nright: non-finite rate rejected at the boundary, with a clear error"},
    ],
}
