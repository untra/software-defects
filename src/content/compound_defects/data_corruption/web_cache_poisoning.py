from ...snippet_loader import read_snippet

RECIPE = {
    "title": "Web Cache Poisoning",
    "slug": "web-cache-poisoning",
    "intent": "An input the cache key ignores gets baked into a stored response and replayed to everyone.",
    "ingredients": ["cache-invalidation", "unconstrained-inputs"],
    "cwes": [
        {"id": "CWE-348", "name": "Use of Less Trusted Source", "url": "https://cwe.mitre.org/data/definitions/348.html", "role": "base", "from": "unconstrained-inputs"},
        {"id": "CWE-349", "name": "Acceptance of Extraneous Untrusted Data With Trusted Data", "url": "https://cwe.mitre.org/data/definitions/349.html", "role": "compound"},
    ],
    "languages": [
        {"name": "Python", "slug": "python", "code": read_snippet("compound-defects/data-corruption/web-cache-poisoning/example.py"),
         "explanation": "An attacker-influenced input the cache key ignores gets stored in a response and replayed to every subsequent user. One request poisons the shared cache; the blast radius is everyone downstream.",
         "output": "poisoned: one crafted header rewrites the page for all users\nkeyed:    host vetted and part of the key -- no shared poisoning"},
    ],
}
