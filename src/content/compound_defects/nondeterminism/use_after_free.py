from ...snippet_loader import read_snippet

RECIPE = {
    "title": "Use-After-Free / Dangling Read",
    "slug": "use-after-free",
    "intent": "A freed allocation is still reachable through a second name; the stale read returns whatever reused the slot.",
    "ingredients": ["aliasing-mutable-defaults", "pointer-mismanagement"],
    "cwes": [
        {"id": "CWE-471", "name": "Modification of Assumed-Immutable Data (MAID)", "url": "https://cwe.mitre.org/data/definitions/471.html", "role": "base", "from": "aliasing-mutable-defaults"},
        {"id": "CWE-416", "name": "Use After Free", "url": "https://cwe.mitre.org/data/definitions/416.html", "role": "base", "from": "pointer-mismanagement"},
        {"id": "CWE-825", "name": "Expired Pointer Dereference", "url": "https://cwe.mitre.org/data/definitions/825.html", "role": "compound"},
    ],
    "languages": [
        {"name": "C", "slug": "c", "code": read_snippet("compound-defects/nondeterminism/use-after-free/example.c"),
         "explanation": "Two names share one allocation; freeing through one leaves the other dangling. What the stale read returns depends on what the allocator handed the freed slot to next -- so it changes run to run and only crashes sometimes.",
         "output": "uaf:   prints stale or reallocated bytes; intermittent crash\nright: dangling alias nulled -- a stale read fails loudly, not silently"},
    ],
}
