from ...snippet_loader import read_snippet

RECIPE = {
    "title": "Stale API After Upgrade (AttributeError)",
    "slug": "stale-api-upgrade",
    "intent": "A mixin reaches for a method a dependency upgrade quietly renamed or removed.",
    "ingredients": ["macro-mixin-misuse", "version-library-mismanagement"],
    "cwes": [
        {"id": "CWE-1104", "name": "Use of Unmaintained Third Party Components", "url": "https://cwe.mitre.org/data/definitions/1104.html", "role": "base", "from": "version-library-mismanagement"},
        {"id": "CWE-758", "name": "Reliance on Undefined, Unspecified, or Implementation-Defined Behavior", "url": "https://cwe.mitre.org/data/definitions/758.html", "role": "compound"},
        {"id": "CWE-754", "name": "Improper Check for Unusual or Exceptional Conditions", "url": "https://cwe.mitre.org/data/definitions/754.html", "role": "compound"},
    ],
    "languages": [
        {"name": "Python", "slug": "python", "code": read_snippet("compound-defects/runtime-errors/stale-api-upgrade/example.py"),
         "explanation": "A mixin reaches for an inherited method a library upgrade quietly dropped; nothing fails at import, only when that path executes after deploy. It relies on behavior the new version no longer guarantees.",
         "output": "bug:   AttributeError: 'Audited' object has no attribute 'log_change'\nright: missing hook degrades to a fallback, not a crash"},
    ],
}
