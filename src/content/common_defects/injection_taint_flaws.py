from ..snippet_loader import read_snippet

LESSON = {
    "slug": "injection-taint-flaws",
    "cwes": [
        {"id": "CWE-74", "name": "Improper Neutralization of Special Elements in Output Used by a Downstream Component ('Injection')", "url": "https://cwe.mitre.org/data/definitions/74.html"},
        {"id": "CWE-89", "name": "Improper Neutralization of Special Elements used in an SQL Command ('SQL Injection')", "url": "https://cwe.mitre.org/data/definitions/89.html"},
        {"id": "CWE-78", "name": "Improper Neutralization of Special Elements used in an OS Command ('OS Command Injection')", "url": "https://cwe.mitre.org/data/definitions/78.html"},
        {"id": "CWE-79", "name": "Improper Neutralization of Input During Web Page Generation ('Cross-site Scripting')", "url": "https://cwe.mitre.org/data/definitions/79.html"},
    ],
    "name": "Injection & Taint Flaws (SAST)",
    "tagline": "untrusted input flowing into a dangerous sink",
    "essence": "Static analysis traces a tainted source to a sink; the fix is to break the flow.",
    "description": "SAST reads the source you wrote and follows untrusted data into dangerous sinks -- SQL, the shell, the filesystem -- plus hardcoded secrets and weak crypto. These are the defects a static scanner flags before the code ever runs.",
    "language_review": "Across all nine languages, libraries that bind parameters or accept argument vectors preserve boundaries that string construction can erase. Type checking alone accepts unsafe strings.",
    "rule_design": "Project analysis. Capture library-specific source and sink arguments, follow resolved bindings and calls, and model each interface separately. Bound parameters are a negative control. Unresolved flow remains unknown.",
    "examples": [
        {
            "title": "SQL Injection",
            "intent": "Untrusted input concatenated into a query is the classic source-to-sink flow.",
            "languages": [
                {"name": "Python", "slug": "python", "code": read_snippet("common-defects/injection-taint-flaws/sql-injection/example.py"),
                 "explanation": "SAST traces the tainted name from an untrusted source into the query sink. Parameterized queries keep data and code separate.",
                 "output": "concat: ' OR '1'='1 returns every row\nparam:  the input is data, never SQL"},
                {"name": "Java", "slug": "java", "code": read_snippet("common-defects/injection-taint-flaws/sql-injection/example.java"),
                 "explanation": "The request parameter is tainted source; the query is the sink. Binding parameters (and parsing to int) breaks the injection.",
                 "output": "concat:   1 OR 1=1 leaks all accounts\nprepared: only a valid id is accepted"},
            ],
        },
        {
            "title": "Command Injection & Path Traversal",
            "intent": "Input handed to a shell or a file path escapes into commands and directories you never intended.",
            "languages": [
                {"name": "JavaScript", "slug": "javascript", "code": read_snippet("common-defects/injection-taint-flaws/command-injection-path-traversal/example.js"),
                 "explanation": "String-interpolating input into a shell command is a sink. execFile bypasses the shell, so metacharacters are inert.",
                 "output": "exec:     '; rm -rf /' runs as a command\nexecFile: the filename is just an argument"},
                {"name": "Python", "slug": "python", "code": read_snippet("common-defects/injection-taint-flaws/command-injection-path-traversal/example.py"),
                 "explanation": "../ sequences in tainted input walk outside the upload dir. Resolve the real path and verify containment before opening.",
                 "output": "naive:   reads /etc/passwd\nguarded: 403 on any escape attempt"},
            ],
        },
        {
            "title": "Hardcoded Secrets",
            "intent": "A credential committed in source leaks through the repo and can't be rotated without a deploy.",
            "languages": [
                {"name": "Python", "slug": "python", "code": read_snippet("common-defects/injection-taint-flaws/hardcoded-secrets/example.py"),
                 "explanation": "Hardcoded credentials are a static-analysis red flag: they leak through the repo's history and can't be rotated without a code change.",
                 "output": "hardcoded: leaked the moment the repo is shared\nenv var:   rotate without touching code"},
            ],
        },
    ],
}
