from ...snippet_loader import read_snippet

RECIPE = {
    "title": "Plugin Registration / Dispatch-Order Divergence",
    "slug": "dispatch-order-divergence",
    "intent": "Handlers auto-register via a decorator whose effective order depends on import/await timing -- so when two claim the same route, which one wins changes run to run.",
    "ingredients": ["macro-mixin-misuse", "async-io-misuse"],
    "cwes": [
        {"id": "CWE-696", "name": "Incorrect Behavior Order", "url": "https://cwe.mitre.org/data/definitions/696.html", "role": "base", "from": "async-io-misuse"},
        {"id": "CWE-758", "name": "Reliance on Undefined, Unspecified, or Implementation-Defined Behavior", "url": "https://cwe.mitre.org/data/definitions/758.html", "role": "compound"},
    ],
    "languages": [
        {"name": "Python", "slug": "python", "code": read_snippet("compound-defects/nondeterminism/dispatch-order-divergence/example.py"),
         "explanation": "A decorator/metaclass that registers code out of sight (macro & mixin misuse) makes the registry a function of import order; when plugins load lazily or via async readiness, that order is unspecified, so duplicate routes resolve to a different handler between runs. Relying on that order is reliance on unspecified behavior (CWE-758). Register in one synchronous phase with explicit priorities and duplicate detection.",
         "output": "implicit: /pay resolves to a different plugin depending on import timing\nright: explicit priority -> the same handler wins every run"},
    ],
}
