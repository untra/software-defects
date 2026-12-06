from ...snippet_loader import read_snippet

RECIPE = {
    "title": "Stored / Second-Order Injection",
    "slug": "stored-injection",
    "intent": "Unvalidated input is persisted once, then trusted every time it is read back out.",
    "ingredients": ["file-network-access", "lack-of-input-validation"],
    "cwes": [
        {"id": "CWE-20", "name": "Improper Input Validation", "url": "https://cwe.mitre.org/data/definitions/20.html", "role": "base", "from": "lack-of-input-validation"},
        {"id": "CWE-89", "name": "SQL Injection", "url": "https://cwe.mitre.org/data/definitions/89.html", "role": "compound"},
        {"id": "CWE-79", "name": "Cross-site Scripting (XSS)", "url": "https://cwe.mitre.org/data/definitions/79.html", "role": "compound"},
    ],
    "languages": [
        {"name": "Python", "slug": "python", "code": read_snippet("compound-defects/data-corruption/stored-injection/example.py"),
         "explanation": "The poison is written once and read forever: unvalidated input persisted to a shared store comes back as executable markup or SQL. The damage is durable and reaches every later reader, not just the attacker.",
         "output": "stored:   one bad row scripts every viewer / re-injects on read\nsanitized: cleaned in, encoded out -- inert at rest"},
    ],
}
