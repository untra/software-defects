from ..snippet_loader import read_snippet

LESSON = {
    "slug": "magic-numbers",
    "cwes": [
        {"id": "CWE-547", "name": "Use of Hard-coded, Security-relevant Constants", "url": "https://cwe.mitre.org/data/definitions/547.html"},
        {"id": "CWE-798", "name": "Use of Hard-coded Credentials", "url": "https://cwe.mitre.org/data/definitions/798.html"},
    ],
    "name": "Magic Numbers",
    "tagline": "literals with no name and no explanation",
    "essence": "A number the reader has to decode is a comment you forgot to write.",
    "description": "Bare literals -- 86400, 0.0825, 200, \"admin\" -- force the reader to reconstruct intent and scatter a value across the codebase with no single place to change it.",
    "language_review": "All nine languages allow literals in business logic. Rust and JVM enums, Go named types and TypeScript literal unions can encode a closed domain. Python, Ruby, JS and C can centralize values in named definitions.",
    "rule_design": "Syntax candidate. Capture numeric and string operands under comparisons, arithmetic and calls. Exclude enum initializers and named definitions. Compare literal roles before proposing one shared constant.",
    "examples": [
        {
            "title": "Name the Intent",
            "intent": "A literal with no name. The reader has to guess what 86400 or 0.0825 means.",
            "languages": [
                {"name": "JavaScript", "slug": "javascript", "code": read_snippet("common-defects/magic-numbers/name-the-intent/example.js"),
                 "explanation": "A named constant documents the value and gives it one place to change. The number stops being a riddle.",
                 "output": "magic: reader greps for 86400 across the repo\nnamed: SECONDS_PER_DAY reads itself"},
            ],
        },
        {
            "title": "Status Codes & Thresholds",
            "intent": "Bare codes and limits live only in the author's head; enums make the legal set explicit.",
            "languages": [
                {"name": "Java", "slug": "java", "code": read_snippet("common-defects/magic-numbers/status-codes-thresholds/example.java"),
                 "explanation": "Enums and constants make illegal values harder to write and legal ones self-explaining.",
                 "output": "magic: 200 could be anything\nenum:  HttpStatus.OK is unambiguous"},
            ],
        },
        {
            "title": "Magic Strings Too",
            "intent": "A literal string is a magic number in disguise -- invisible to the type checker, easy to mistype.",
            "languages": [
                {"name": "Python", "slug": "python", "code": read_snippet("common-defects/magic-numbers/magic-strings-too/example.py"),
                 "explanation": "A literal string is as magic as a literal number: the type checker can't see it and a typo fails silently. An enum names the legal set.",
                 "output": "string: 'Admin' != 'admin', silent deny\nenum:   one canonical value"},
            ],
        },
    ],
}
