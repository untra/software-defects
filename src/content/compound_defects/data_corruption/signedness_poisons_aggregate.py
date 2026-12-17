from ...snippet_loader import read_snippet

RECIPE = {
    "title": "Signed/Unsigned Conversion Poisons a Shared Aggregate",
    "slug": "signedness-poisons-aggregate",
    "intent": "A value that can be negative is converted to unsigned before being folded into a shared, contended total -- the conversion turns it into a huge positive number that permanently skews the aggregate.",
    "ingredients": ["type-errors", "resource-contention"],
    "cwes": [
        {"id": "CWE-195", "name": "Signed to Unsigned Conversion Error", "url": "https://cwe.mitre.org/data/definitions/195.html", "role": "base", "from": "type-errors"},
        {"id": "CWE-682", "name": "Incorrect Calculation", "url": "https://cwe.mitre.org/data/definitions/682.html", "role": "compound"},
    ],
    "languages": [
        {"name": "C", "slug": "c", "code": read_snippet("compound-defects/data-corruption/signedness-poisons-aggregate/example.c"),
         "explanation": "Casting a legitimately-negative value to an unsigned type implicitly maps it to a huge positive number (CWE-195); folded into a shared running total under contention, that one conversion produces an incorrect calculation (CWE-682) every reader of the aggregate now inherits -- permanent, not a crash. Keep the numeric type signed (and wide enough) from input through aggregation.",
         "output": "unsigned: one negative delta -> the shared total jumps by ~1.8e19, forever\nright: signed aggregation -> negatives subtract correctly; the total stays valid"},
    ],
}
