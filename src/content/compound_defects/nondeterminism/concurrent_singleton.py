from ...snippet_loader import read_snippet

RECIPE = {
    "title": "Concurrent Singleton Mutation",
    "slug": "concurrent-singleton",
    "intent": "One shared object with mutable per-call state, hit by many threads, lets one request's data bleed into another's.",
    "ingredients": ["this-mutation", "cross-boundary-state-exposure"],
    "cwes": [
        {"id": "CWE-471", "name": "Modification of Assumed-Immutable Data (MAID)", "url": "https://cwe.mitre.org/data/definitions/471.html", "role": "base", "from": "this-mutation"},
        {"id": "CWE-567", "name": "Unsynchronized Access to Shared Data in a Multithreaded Context", "url": "https://cwe.mitre.org/data/definitions/567.html", "role": "base", "from": "cross-boundary-state-exposure"},
        {"id": "CWE-488", "name": "Exposure of Data Element to Wrong Session", "url": "https://cwe.mitre.org/data/definitions/488.html", "role": "compound"},
    ],
    "languages": [
        {"name": "Java", "slug": "java", "code": read_snippet("compound-defects/nondeterminism/concurrent-singleton/example.java"),
         "explanation": "SimpleDateFormat mutates fields on `this` inside format(); a single shared instance hit by concurrent requests lets one thread's date bleed into another's output. The immutable DateTimeFormatter has no mutable receiver to race over.",
         "output": "shared: request A's output carries request B's date (sometimes)\nright: immutable formatter -- safe to share across all threads"},
    ],
}
