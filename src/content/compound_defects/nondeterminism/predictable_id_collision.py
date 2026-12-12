from ...snippet_loader import read_snippet

RECIPE = {
    "title": "Predictable ID Collision Under Load",
    "slug": "predictable-id-collision",
    "intent": "Deriving a 'unique' id from the clock works until two requests land in the same tick.",
    "ingredients": ["time-money-entropy", "race-conditions"],
    "cwes": [
        {"id": "CWE-330", "name": "Use of Insufficiently Random Values", "url": "https://cwe.mitre.org/data/definitions/330.html", "role": "base", "from": "time-money-entropy"},
        {"id": "CWE-366", "name": "Race Condition within a Thread", "url": "https://cwe.mitre.org/data/definitions/366.html", "role": "base", "from": "race-conditions"},
        {"id": "CWE-340", "name": "Generation of Predictable Numbers or Identifiers", "url": "https://cwe.mitre.org/data/definitions/340.html", "role": "compound"},
        {"id": "CWE-362", "name": "Race Condition", "url": "https://cwe.mitre.org/data/definitions/362.html", "role": "compound"},
    ],
    "languages": [
        {"name": "Python", "slug": "python", "code": read_snippet("compound-defects/nondeterminism/predictable-id-collision/example.py"),
         "explanation": "A timestamp looks unique until two requests share a tick; under concurrency that window is hit constantly, and the duplicate id appears only under load -- never on a developer's single call.",
         "output": "race:  two requests share id 1718...204 -> one record overwrites the other\nright: independent ids; no timing-dependent collisions"},
    ],
}
