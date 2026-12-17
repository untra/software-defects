from ..snippet_loader import read_snippet

LESSON = {
    "slug": "dry-rule-of-three",
    "cwes": [
        {"id": "CWE-1041", "name": "Use of Redundant Code", "url": "https://cwe.mitre.org/data/definitions/1041.html"},
        {"id": "CWE-710", "name": "Improper Adherence to Coding Standards", "url": "https://cwe.mitre.org/data/definitions/710.html"},
    ],
    "name": "DRY -- Don't Repeat Yourself",
    "tagline": "extract on the third repeat, not the first",
    "essence": "Two copies is a coincidence; three is a pattern that has earned a name.",
    "description": "DRY says every piece of knowledge has one authoritative home. The rule of three tempers it: don't abstract until the third occurrence, or you'll build the wrong abstraction and couple things that should move apart.",
    "language_review": "JS, TS, Python, Ruby, Go, Rust, Java, Kotlin and C all support functions that can own a repeated rule. No compiler can decide whether similar operations should evolve together.",
    "rule_design": "Project analysis. Cluster three distinct blocks by normalized control flow and calls. Retain file locations and differing operands. Review whether they encode one policy before extracting a function.",
    "examples": [
        {
            "title": "The Rule of Three",
            "intent": "When to extract: the first copy is fine, the second is a coincidence, the third confirms a pattern.",
            "languages": [
                {"name": "Python", "slug": "python", "code": read_snippet("common-defects/dry-rule-of-three/the-rule-of-three/example.py"),
                 "explanation": "Two occurrences may be coincidence; the third confirms a real pattern. Extracting too early guesses the wrong shape.",
                 "output": "early: an abstraction that fights the 3rd case\nthree: extract once the pattern is proven"},
            ],
        },
        {
            "title": "Knowledge, Not Code",
            "intent": "Two snippets that look identical can encode different decisions. DRY-ing them couples the unrelated.",
            "languages": [
                {"name": "JavaScript", "slug": "javascript", "code": read_snippet("common-defects/dry-rule-of-three/knowledge-not-code/example.js"),
                 "explanation": "DRY is about single sources of knowledge, not identical text. Merging coincidentally-equal code couples decisions that should evolve independently.",
                 "output": "merged:   changing tip silently changes tax\nseparate: each rate evolves on its own"},
            ],
        },
        {
            "title": "Single Source of Truth",
            "intent": "Knowledge with one home cannot disagree with itself; copies eventually do.",
            "languages": [
                {"name": "Go", "slug": "go", "code": read_snippet("common-defects/dry-rule-of-three/single-source-of-truth/example.go"),
                 "explanation": "A rule with a single definition cannot contradict itself. The drifted copy is a bug the original never had.",
                 "output": "copies: two patterns, one concept\nshared: PhoneRE, defined once"},
            ],
        },
    ],
}
