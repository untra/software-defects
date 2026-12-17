from ...snippet_loader import read_snippet

RECIPE = {
    "title": "Config / Environment Drift Crash",
    "slug": "config-drift-crash",
    "intent": "An upgrade renames the config key the code still reads directly; the service boots fine and dies on the first request in the new environment.",
    "ingredients": ["impure-functions", "version-library-mismanagement"],
    "cwes": [
        {"id": "CWE-1108", "name": "Excessive Reliance on Global Variables", "url": "https://cwe.mitre.org/data/definitions/1108.html", "role": "base", "from": "impure-functions"},
        {"id": "CWE-1104", "name": "Use of Unmaintained Third Party Components", "url": "https://cwe.mitre.org/data/definitions/1104.html", "role": "base", "from": "version-library-mismanagement"},
        {"id": "CWE-248", "name": "Uncaught Exception", "url": "https://cwe.mitre.org/data/definitions/248.html", "role": "compound"},
        {"id": "CWE-754", "name": "Improper Check for Unusual or Exceptional Conditions", "url": "https://cwe.mitre.org/data/definitions/754.html", "role": "compound"},
    ],
    "languages": [
        {"name": "Python", "slug": "python", "code": read_snippet("compound-defects/runtime-errors/config-drift-crash/example.py"),
         "explanation": "Reading os.environ by key couples the code to a contract the platform can change between versions. After an upgrade renames the key, the process imports fine and throws an uncaught KeyError on first use -- in the new environment only. Centralize config access with explicit presence checks and a migration-aware error.",
         "output": "drifted: KeyError: 'RPC_TIMEOUT_MS' on the first request after deploy\nright: a clear ConfigError naming the renamed key; no surprise mid-request"},
    ],
}
