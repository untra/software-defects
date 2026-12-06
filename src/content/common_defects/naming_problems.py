from ..snippet_loader import read_snippet

LESSON = {
    "slug": "naming-problems",
    "cwes": [
        {"id": "CWE-1099", "name": "Inconsistent Naming Conventions for Identifiers", "url": "https://cwe.mitre.org/data/definitions/1099.html"},
        {"id": "CWE-1078", "name": "Inappropriate Source Code Style or Formatting", "url": "https://cwe.mitre.org/data/definitions/1078.html"},
    ],
    "name": "Naming Problems",
    "tagline": "names that have to be decoded before they're understood",
    "essence": "Good names are the cheapest documentation you'll ever write.",
    "description": "Opaque abbreviations, inconsistent vocabulary, and classes named like verbs force the reader to reconstruct meaning the code should have stated outright.",
    "language_review": "All nine permit opaque names. Go capitalization controls export, Rust conventions distinguish types from bindings, and JVM overrides may inherit names from an interface. Preserve those contracts when renaming.",
    "rule_design": "Syntax candidate. Capture declarations by grammar and scope, then compare with local naming conventions or the project glossary. Exclude generated names, overridden API names and conventional short loop variables. Clarity requires human review.",
    "examples": [
        {
            "title": "Opaque Abbreviations",
            "intent": "Single letters and abbreviations make the reader rebuild meaning from the body.",
            "languages": [
                {"name": "Python", "slug": "python", "code": read_snippet("common-defects/naming-problems/opaque-abbreviations/example.py"),
                 "explanation": "proc/d/x force the reader to reconstruct meaning from the body. Verb-phrase functions and noun-phrase data tell the story.",
                 "output": "proc(d, x):              opaque\nusers_older_than(...):   reads like a sentence"},
            ],
        },
        {
            "title": "Inconsistent Vocabulary",
            "intent": "Three words for one idea is three things to memorize and a daily source of confusion.",
            "languages": [
                {"name": "JavaScript", "slug": "javascript", "code": read_snippet("common-defects/naming-problems/inconsistent-vocabulary/example.js"),
                 "explanation": "Consistency is a naming quality. One concept should wear one word everywhere it appears.",
                 "output": "mixed:      three names, one concept, daily confusion\nconsistent: predictable API, less to memorize"},
            ],
        },
        {
            "title": "Nouns and Verbs",
            "intent": "Objects are noun phrases; methods are verb phrases; booleans read as yes/no questions.",
            "languages": [
                {"name": "TypeScript", "slug": "typescript", "code": read_snippet("common-defects/naming-problems/nouns-and-verbs/example.ts"),
                 "explanation": "Objects and classes are noun phrases; methods and functions are verb phrases; booleans read as questions (isAdult).",
                 "output": "DoValidation.result(): backwards\nAgePolicy.isAdult():   reads like a sentence"},
            ],
        },
    ],
}
