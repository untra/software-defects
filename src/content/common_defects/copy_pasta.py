from ..snippet_loader import read_snippet

LESSON = {
    "slug": "copy-pasta",
    "cwes": [
        {"id": "CWE-1041", "name": "Use of Redundant Code", "url": "https://cwe.mitre.org/data/definitions/1041.html"},
    ],
    "name": "Copy-Pasta Mistakes",
    "tagline": "the same logic pasted until the copies disagree",
    "essence": "Every paste is a future bug: one copy gets fixed, the others rot.",
    "description": "Duplicated logic drifts apart. A fix applied to one copy and missed in the others is the most common way a closed bug quietly reopens.",
    "language_review": "All nine languages permit copied business rules to drift. A type checker accepts two different integer thresholds. Keep one owner for a shared constraint.",
    "rule_design": "Project analysis. Fingerprint statement subtrees across files. Normalize binding names and layout, retain differing operators and literals, and show both sites. Exclude generated code and short idioms. Two similar validators need a shared domain invariant before disagreement counts as a defect.",
    "examples": [
        {
            "title": "Validation That Drifts",
            "intent": "The same check pasted in two places. Now a fix is two fixes -- and you'll miss one.",
            "languages": [
                {"name": "JavaScript", "slug": "javascript", "code": read_snippet("common-defects/copy-pasta/validation-that-drifts/example.js"),
                 "explanation": "Copies drift. The pasted check used 255, the original 254 -- a bug born the moment someone duplicated it.",
                 "output": "copies: two rules that disagree by one\nshared: one rule, fixed once, applied everywhere"},
            ],
        },
        {
            "title": "Auth Copied Per Endpoint",
            "intent": "Copy-pasta is most dangerous where it guards access -- one forgotten copy is an open door.",
            "languages": [
                {"name": "Python", "slug": "python", "code": read_snippet("common-defects/copy-pasta/auth-copied-per-endpoint/example.py"),
                 "explanation": "Auth is exactly where copy-pasta turns into a vulnerability -- one forgotten copy is an open door.",
                 "output": "copied:    miss one endpoint -> privilege escalation\ndecorator: the rule can't be forgotten"},
            ],
        },
        {
            "title": "The Pasted Constant",
            "intent": "A duplicated literal gets 'tuned' in one place only, and the copies silently disagree.",
            "languages": [
                {"name": "TypeScript", "slug": "typescript", "code": read_snippet("common-defects/copy-pasta/the-pasted-constant/example.ts"),
                 "explanation": "Duplicated literals drift independently. A single exported constant has one value and one place to change it.",
                 "output": "pasted: 30000 vs 3000 -- which is right?\nshared: RETRY_MS, identical everywhere"},
            ],
        },
    ],
}
