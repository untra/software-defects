from ...snippet_loader import read_snippet

RECIPE = {
    "title": "Lossy Coercion Poisons a Shared Ledger",
    "slug": "lossy-coercion-ledger",
    "intent": "A value silently narrowed to the wrong type is added to a shared running total; the lock keeps the write safe but cannot restore the meaning the coercion threw away.",
    "ingredients": ["type-errors", "threading-mutexes"],
    "cwes": [
        {"id": "CWE-704", "name": "Incorrect Type Conversion or Cast", "url": "https://cwe.mitre.org/data/definitions/704.html", "role": "base", "from": "type-errors"},
        {"id": "CWE-682", "name": "Incorrect Calculation", "url": "https://cwe.mitre.org/data/definitions/682.html", "role": "compound"},
    ],
    "languages": [
        {"name": "Python", "slug": "python", "code": read_snippet("compound-defects/data-corruption/lossy-coercion-ledger/example.py"),
         "explanation": "int(amount) discards the fractional cents before the value ever reaches the shared ledger. The mutex makes the increment thread-safe, but it locks in an already-wrong number; every contributor under-reports and the shared total is permanently, unreconcilably low. Carry an exact type (integer cents / Decimal) so no meaning is lost at the coercion.",
         "output": "lossy: the shared total drifts low by the truncated remainder, forever\nright: exact integer cents; the aggregate reconciles to the penny"},
    ],
}
