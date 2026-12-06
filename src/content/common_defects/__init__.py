from importlib import import_module

LESSON_MODULES = (
    "copy_pasta",
    "dry_rule_of_three",
    "magic_numbers",
    "off_by_one_errors",
    "naming_problems",
    "error_handling",
    "dependency_issues",
    "injection_taint_flaws",
    "runtime_integration_flaws",
    "hermetic_failure",
)

FAMILY = {
    "id": "common-defects",
    "cwe_pillar": {"id": "CWE-710", "name": "Improper Adherence to Coding Standards", "url": "https://cwe.mitre.org/data/definitions/710.html"},
    "name": "Common Software Defects",
    "short_name": "Common",
    "category": "common",
    "tagline": "the everyday smells beneath the stateful ones",
    "color_primary": "94A3B8",
    "color_secondary": "CBD5E1",
    "color_deep": "64748B",
    "description": "The everyday defects in every codebase, read by how they're caught: readability smells a reviewer sees (duplication, magic numbers, bad names), correctness bugs tests catch (DRY violations, off-by-one, sloppy error handling), and security defects a scanner finds (SCA, SAST, DAST). Most don't crash on their own -- they make the stateful bugs harder to see, and the worst of them become vulnerabilities.",
    "essence": "Code smells suggest software defects; software defects suggest vulnerabilities. These are the smells everyone makes.",
    "practice": "Unlike the three stateful families, these defects rarely crash on their own — they're the everyday smells that make the stateful bugs harder to see, and the worst of them harden into vulnerabilities. Hermetic failure cuts across three groups: a reviewer or linter spots the readability smells (copy-pasta, magic numbers, bad names), tests and types catch the correctness bugs (DRY violations, off-by-one, sloppy error handling), and a scanner finds the security defects (dependency drift via SCA, injectable code via SAST, runtime exposure via DAST). It shows up as anything from a fix you must make in five places to a query a pen-tester turns into a breach — and the tools that make it easy are the most ordinary ones in the editor: copy & paste, a hard-coded literal, an empty catch, an unpinned dependency.",
    "symptoms": [
        "The same change has to be made in several places",
        "Numbers and strings with no explanation",
        "Names that have to be decoded before they're understood",
        "Errors swallowed by empty catch blocks",
        "\u201cWorks on my machine\u201d traced to a version drift",
        "A scanner flags an injectable query or an exposed endpoint",
    ],
    "causes": [
        "copy-pasta & DRY violations",
        "magic numbers and strings",
        "off-by-one boundaries",
        "naming problems",
        "swallowed or fail-open error handling",
        "unpinned, unscanned dependencies",
        "untrusted input reaching a dangerous sink",
    ],
    "tools_hurt": [
        "copy & paste",
        "hard-coded literals",
        "abbreviations & single letters",
        "empty catch / except blocks",
        "unpinned dependencies",
        "string-built SQL, shells, and paths",
    ],
    "philosophies": [
        {"name": "DRY: Don't Repeat Yourself", "url": "https://en.wikipedia.org/wiki/Don%27t_repeat_yourself"},
        {"name": "Refactoring Guru: Code Smells", "url": "https://refactoring.guru/refactoring/smells"},
        {"name": "OWASP Top Ten", "url": "https://owasp.org/www-project-top-ten/"},
        {"name": "Semantic Versioning", "url": "https://semver.org/"},
        {"name": "Lockfiles for all", "url": "https://classic.yarnpkg.com/blog/2016/11/24/lockfiles-for-all/"},
    ],
    "two_hard_note": "naming things",
    # Good names have these qualities (slide 18)
    "name_qualities": {
        "title": "Good names have these qualities",
        "items": [
            ("Explicit", "say what it is, not what it abbreviates"),
            ("Grokable", "understood at a glance, in context"),
            ("Consistent", "the same idea wears the same word everywhere"),
            ("Meaningful", "carries intent, not implementation"),
            ("Pronounceable", "you can say it out loud in a standup"),
            ("Intentional", "chosen, not whatever was typed first"),
            ("Namespaced", "scoped so two ideas don't collide"),
        ],
        "rule": "Objects & classes are noun phrases. Methods & functions are verb phrases.",
    },
    # The original nine lessons are grouped by how each is caught:
    # readability (reviewer/linter), correctness (tests/types), security (scanner).
    "defects": [import_module(f".{name}", __package__).LESSON for name in LESSON_MODULES],
}
