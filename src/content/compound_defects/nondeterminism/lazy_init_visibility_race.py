from ...snippet_loader import read_snippet

RECIPE = {
    "title": "Lazy-Init Visibility Race (Double-Checked Locking)",
    "slug": "lazy-init-visibility-race",
    "intent": "A thread sees the singleton's reference published before its fields are -- so it reads a half-built object, but only on the rare interleaving.",
    "ingredients": ["improper-initialization", "threading-mutexes"],
    "cwes": [
        {"id": "CWE-667", "name": "Improper Locking", "url": "https://cwe.mitre.org/data/definitions/667.html", "role": "base", "from": "threading-mutexes"},
        {"id": "CWE-543", "name": "Use of Singleton Pattern Without Synchronization in a Multithreaded Context", "url": "https://cwe.mitre.org/data/definitions/543.html", "role": "base", "from": "improper-initialization"},
        {"id": "CWE-609", "name": "Double-Checked Locking", "url": "https://cwe.mitre.org/data/definitions/609.html", "role": "compound"},
    ],
    "languages": [
        {"name": "Java", "slug": "java", "code": read_snippet("compound-defects/nondeterminism/lazy-init-visibility-race/example.java"),
         "explanation": "Without volatile, the constructor's writes and the reference assignment can be reordered, so a second thread reading inst can see a non-null reference to an object whose fields are still defaults. It only fires on the exact interleaving + visibility window, so it survives every single-threaded test. volatile (or an initialization-on-demand holder) makes the publication safe.",
         "output": "broken: rare reads of a half-initialized singleton; vanishes under a debugger\nright: safe publication -- every reader sees a fully-built Config"},
    ],
}
