from ...snippet_loader import read_snippet

RECIPE = {
    "title": "Concurrent Modification During Iteration",
    "slug": "concurrent-modification",
    "intent": "One actor mutates a shared collection while another walks it — the loop sometimes throws, sometimes silently skips.",
    "ingredients": ["for-loop-control-flow", "threading-mutexes"],
    "cwes": [
        {"id": "CWE-820", "name": "Missing Synchronization", "url": "https://cwe.mitre.org/data/definitions/820.html", "role": "base", "from": "threading-mutexes"},
        {"id": "CWE-362", "name": "Race Condition", "url": "https://cwe.mitre.org/data/definitions/362.html", "role": "compound"},
        {"id": "CWE-567", "name": "Unsynchronized Access to Shared Data in a Multithreaded Context", "url": "https://cwe.mitre.org/data/definitions/567.html", "role": "compound"},
    ],
    "languages": [
        {"name": "Python", "slug": "python", "code": read_snippet("compound-defects/nondeterminism/concurrent-modification/example.py"),
         "explanation": "Reading and writing one collection from two actors with no lock makes the iterator's behavior depend on timing: sometimes it raises, sometimes it skips or double-visits entries. The failure mode changes run to run.",
         "output": "race:  RuntimeError: dictionary changed size during iteration (sometimes)\nright: snapshot iterated; mutation serialized, no surprise"},
    ],
}
