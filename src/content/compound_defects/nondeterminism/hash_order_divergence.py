from ...snippet_loader import read_snippet

RECIPE = {
    "title": "Hash-Seed Serialization Divergence",
    "slug": "hash-order-divergence",
    "intent": "A cache key built by iterating an unordered set differs each process, because the hash seed is randomized -- so the cache never hits and 'it works on my machine.'",
    "ingredients": ["impure-functions", "cache-invalidation"],
    "cwes": [
        {"id": "CWE-758", "name": "Reliance on Undefined, Unspecified, or Implementation-Defined Behavior", "url": "https://cwe.mitre.org/data/definitions/758.html", "role": "base", "from": "impure-functions"},
        {"id": "CWE-340", "name": "Generation of Predictable Numbers or Identifiers", "url": "https://cwe.mitre.org/data/definitions/340.html", "role": "compound"},
    ],
    "languages": [
        {"name": "Python", "slug": "python", "code": read_snippet("compound-defects/nondeterminism/hash-order-divergence/example.py"),
         "explanation": "Python (and Go map) iteration order depends on a per-process-randomized hash seed -- implementation-defined behavior (CWE-758). A key derived from that order diverges between workers, so the shared cache constantly misses in production yet 'works' in a single-process dev run. Sort before joining to make the key a pure function of the inputs.",
         "output": "unsorted: every worker derives a different key -> cache hit-rate ~0 in prod\nsorted:   one stable key across all processes -> the cache actually hits"},
    ],
}
