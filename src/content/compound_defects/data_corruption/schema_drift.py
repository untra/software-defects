from ...snippet_loader import read_snippet

RECIPE = {
    "title": "Schema Drift / Mixed-Version Write",
    "slug": "schema-drift",
    "intent": "Two deployed versions share one store with no schema contract, so one writes what the other can't read.",
    "ingredients": ["file-network-access", "unconstrained-inputs"],
    "cwes": [
        {"id": "CWE-20", "name": "Improper Input Validation", "url": "https://cwe.mitre.org/data/definitions/20.html", "role": "base", "from": "unconstrained-inputs"},
        {"id": "CWE-345", "name": "Insufficient Verification of Data Authenticity", "url": "https://cwe.mitre.org/data/definitions/345.html", "role": "compound"},
    ],
    "languages": [
        {"name": "Python", "slug": "python", "code": read_snippet("compound-defects/data-corruption/schema-drift/example.py"),
         "explanation": "Two versions out of lockstep (shared) writing a field with no contract (unstructured) silently poison the store. Nothing crashes; the data just means two things at once.",
         "output": "drift:     amount means cents OR dollars by writer\nversioned: reader rejects data it can't interpret"},
    ],
}
