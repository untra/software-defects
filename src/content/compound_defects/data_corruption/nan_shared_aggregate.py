from ...snippet_loader import read_snippet

RECIPE = {
    "title": "NaN Poisons a Shared Aggregate",
    "slug": "nan-shared-aggregate",
    "intent": "A single divide-by-zero feeds NaN into a shared running total; NaN is absorbing, so every later reader gets garbage forever.",
    "ingredients": ["divide-by-zero", "threading-mutexes"],
    "cwes": [
        {"id": "CWE-369", "name": "Divide By Zero", "url": "https://cwe.mitre.org/data/definitions/369.html", "role": "base", "from": "divide-by-zero"},
        {"id": "CWE-682", "name": "Incorrect Calculation", "url": "https://cwe.mitre.org/data/definitions/682.html", "role": "compound"},
    ],
    "languages": [
        {"name": "Python", "slug": "python", "code": read_snippet("compound-defects/data-corruption/nan-shared-aggregate/example.py"),
         "explanation": "NaN is absorbing: once a single divide-by-zero feeds NaN into the shared running total, every later add stays NaN and every reader downstream sees garbage. The lock makes the write thread-safe but cannot un-poison the value -- the corruption is permanent and shared. Validate the numeric domain before it crosses into shared state.",
         "output": "poisoned: one n==0 sample -> shared sum is NaN for all readers, forever\nright: non-finite values rejected; the shared aggregate stays valid"},
    ],
}
