from ..snippet_loader import read_snippet

LESSON = {
    "slug": "lack-of-input-validation",
    "cwes": [
        {"id": "CWE-20", "name": "Improper Input Validation", "url": "https://cwe.mitre.org/data/definitions/20.html"},
        {"id": "CWE-89", "name": "Improper Neutralization of Special Elements used in an SQL Command ('SQL Injection')", "url": "https://cwe.mitre.org/data/definitions/89.html"},
        {"id": "CWE-1284", "name": "Improper Validation of Specified Quantity in Input", "url": "https://cwe.mitre.org/data/definitions/1284.html"},
    ],
    "name": "Lack of Input Validation",
    "tagline": "trusting data you did not create",
    "essence": "Read values are assumed correct, written values assumed safe, executed values assumed benign \u2014 until proven otherwise.",
    "description": "The Input Validation Rules of Thumb in one defect: reading expects trustworthy data, writing expects well-formed data, executing expects code for the right interpreter. Skip the check at the boundary and the whole program inherits the lie.",
    "examples": [
        {
            "title": "Executing Unvalidated Input",
            "intent": "An executed value is code, and unvalidated input becomes code for the wrong interpreter.",
            "languages": [
                {"name": "Python", "slug": "python", "code": read_snippet("unstructured-state/lack-of-input-validation/executing-unvalidated-input/example.py"),
                 "explanation": "String-building SQL lets input cross from data into code. Parameters keep the interpreter from ever seeing input as syntax.",
                 "output": "concatenated:  input can rewrite the query\nparameterized: input is always a bound value"},
                {"name": "Bash", "slug": "bash", "code": read_snippet("unstructured-state/lack-of-input-validation/executing-unvalidated-input/example.sh"),
                 "explanation": "eval turns text into commands. An allow-list of known-good values is the only safe way to branch on outside input.",
                 "output": "eval: arbitrary command execution\ncase: only 'full' or 'incremental' accepted"},
            ],
        },
        {
            "title": "Reading an Untrusted Payload",
            "intent": "Read values are assumed correct and up-to-date; assume nothing until you have validated the shape.",
            "languages": [
                {"name": "TypeScript", "slug": "typescript", "code": read_snippet("unstructured-state/lack-of-input-validation/reading-an-untrusted-payload/example.ts"),
                 "explanation": "'as User' is a compile-time fiction; at runtime the data can be anything. A schema (zod, io-ts) verifies the shape and hands back a value you can trust.",
                 "output": "cast:   TypeError: Cannot read 'toLowerCase' of undefined\nschema: throws 'email: Required' at the boundary"},
                {"name": "Python", "slug": "python", "code": read_snippet("unstructured-state/lack-of-input-validation/reading-an-untrusted-payload/example.py"),
                 "explanation": "Validating into a model turns a scattering of runtime errors into one clear failure at the door, with the type guaranteed afterward.",
                 "output": "raw:       KeyError('amount') deep in charge()\nvalidated: ValidationError('amount: must be > 0')"},
            ],
        },
    ],
}
