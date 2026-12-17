from ...snippet_loader import read_snippet

RECIPE = {
    "title": "Cross-Session Contamination",
    "slug": "cross-session-contamination",
    "intent": "Per-request data written into a shared singleton with no validation lets one user's input overwrite the field another user then reads.",
    "ingredients": ["cross-boundary-state-exposure", "lack-of-input-validation"],
    "cwes": [
        {"id": "CWE-20", "name": "Improper Input Validation", "url": "https://cwe.mitre.org/data/definitions/20.html", "role": "base", "from": "lack-of-input-validation"},
        {"id": "CWE-567", "name": "Unsynchronized Access to Shared Data in a Multithreaded Context", "url": "https://cwe.mitre.org/data/definitions/567.html", "role": "base", "from": "cross-boundary-state-exposure"},
        {"id": "CWE-488", "name": "Exposure of Data Element to Wrong Session", "url": "https://cwe.mitre.org/data/definitions/488.html", "role": "compound"},
    ],
    "languages": [
        {"name": "Python", "slug": "python", "code": read_snippet("compound-defects/data-corruption/cross-session-contamination/example.py"),
         "explanation": "A singleton holds one slot for a value every concurrent request writes; with no validation and no isolation, one user's input overwrites the field another user then reads -- their data crosses the session boundary. Validate the input and keep per-request state with the request.",
         "output": "shared: request B renders with request A's locale (and vice versa)\nright: validated, per-request value -- no state crosses the boundary"},
    ],
}
