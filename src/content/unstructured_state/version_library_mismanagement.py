from ..snippet_loader import read_snippet

LESSON = {
    "slug": "version-library-mismanagement",
    "cwes": [
        {"id": "CWE-1395", "name": "Dependency on Vulnerable Third-Party Component", "url": "https://cwe.mitre.org/data/definitions/1395.html"},
        {"id": "CWE-1104", "name": "Use of Unmaintained Third Party Components", "url": "https://cwe.mitre.org/data/definitions/1104.html"},
        {"id": "CWE-937", "name": "Using Components with Known Vulnerabilities", "url": "https://cwe.mitre.org/data/definitions/937.html"},
    ],
    "name": "Version & Library Mismanagement",
    "tagline": "dependencies drifting out from under you",
    "essence": "The code you tested and the code that ships resolve to different library versions.",
    "description": "Floating version ranges, unpinned lockfiles, and copy-pasted helpers make the dependency tree itself unstructured input. A 'patch' bump changes behavior, two libraries demand incompatible versions, and 'works on my machine' becomes a deployment incident.",
    "examples": [
        {
            "title": "The Caret That Shipped a Surprise",
            "intent": "A floating range pulls a new version you never tested at build time.",
            "languages": [
                {"name": "JSON", "slug": "json", "code": read_snippet("unstructured-state/version-library-mismanagement/the-caret-that-shipped-a-surprise/example.json"),
                 "explanation": "^1.2.0 means 'any 1.x' -- a minor release with a behavior change installs silently. A committed lockfile plus npm ci makes installs reproducible.",
                 "output": "^1.2.0: build A gets 1.2.0, build B gets 1.4.7\nnpm ci: every build gets the locked version"},
                {"name": "Python", "slug": "python", "code": read_snippet("unstructured-state/version-library-mismanagement/the-caret-that-shipped-a-surprise/example.py"),
                 "explanation": "Unpinned requirements resolve to 'whatever is newest today'. Pinning makes the dependency set part of the code you reviewed.",
                 "output": "unpinned: prod pulls a newer, untested urllib3\npinned:   prod matches the tested set exactly"},
            ],
        },
        {
            "title": "Copy-Pasta Drift",
            "intent": "A helper copied into three services becomes three subtly different helpers.",
            "languages": [
                {"name": "JavaScript", "slug": "javascript", "code": read_snippet("unstructured-state/version-library-mismanagement/copy-pasta-drift/example.js"),
                 "explanation": "Copied code forks silently: a fix applied to one copy never reaches the others. The duplication is the version-mismanagement.",
                 "output": "service-a: Feb 2024 -> 29 (fixed)\nservice-b: Feb 2024 -> 28 (stale copy)"},
                {"name": "JSON", "slug": "json", "code": read_snippet("unstructured-state/version-library-mismanagement/copy-pasta-drift/example.json"),
                 "explanation": "Extracting the helper into a versioned package replaces N drifting copies with one dependency every consumer pins.",
                 "output": "copies:  N forks, fixes diverge\npackage: one fix, bump the version everywhere"},
            ],
        },
    ],
}
