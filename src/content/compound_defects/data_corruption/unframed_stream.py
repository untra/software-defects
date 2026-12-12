from ...snippet_loader import read_snippet

RECIPE = {
    "title": "Unframed Stream Corruption",
    "slug": "unframed-stream",
    "intent": "Reading a byte stream in fixed chunks with no length contract lets records split and merge — then persist mis-framed.",
    "ingredients": ["async-io-misuse", "unconstrained-inputs"],
    "cwes": [
        {"id": "CWE-400", "name": "Uncontrolled Resource Consumption", "url": "https://cwe.mitre.org/data/definitions/400.html", "role": "base", "from": "unconstrained-inputs"},
        {"id": "CWE-130", "name": "Improper Handling of Length Parameter Inconsistency", "url": "https://cwe.mitre.org/data/definitions/130.html", "role": "base", "from": "async-io-misuse"},
        {"id": "CWE-240", "name": "Improper Handling of Inconsistent Structural Elements", "url": "https://cwe.mitre.org/data/definitions/240.html", "role": "compound"},
    ],
    "languages": [
        {"name": "Python", "slug": "python", "code": read_snippet("compound-defects/data-corruption/unframed-stream/example.py"),
         "explanation": "A byte stream has no inherent message boundaries; reading fixed chunks with no length prefix lets one record split and the next merge. The mis-framed bytes are written to the store and read back as garbage -- durable corruption, not a transient glitch.",
         "output": "unframed: messages split/merge -> mis-framed records persisted corrupt\nframed:   exact length read; each record stored intact"},
    ],
}
