from ..snippet_loader import read_snippet

LESSON = {
    "slug": "runtime-integration-flaws",
    "cwes": [
        {"id": "CWE-352", "name": "Cross-Site Request Forgery (CSRF)", "url": "https://cwe.mitre.org/data/definitions/352.html"},
        {"id": "CWE-918", "name": "Server-Side Request Forgery (SSRF)", "url": "https://cwe.mitre.org/data/definitions/918.html"},
        {"id": "CWE-601", "name": "URL Redirection to Untrusted Site ('Open Redirect')", "url": "https://cwe.mitre.org/data/definitions/601.html"},
        {"id": "CWE-200", "name": "Exposure of Sensitive Information to an Unauthorized Actor", "url": "https://cwe.mitre.org/data/definitions/200.html"},
    ],
    "name": "Runtime & Integration Flaws (DAST)",
    "tagline": "defects you only see when the app is running",
    "essence": "DAST pokes the live app from outside; these bugs hide in behavior, not source.",
    "description": "Dynamic testing exercises the running system from the perimeter: reflected XSS, crash-under-malformed-input, and security misconfiguration. They are invisible to a static read of any single function -- you have to run the thing to see them.",
    "language_review": "In all nine languages, framework defaults, middleware order and deployed configuration influence the outcome. Memory safety still permits unhandled errors. Exercise the actual response and configuration in a controlled integration test.",
    "rule_design": "External evidence. Capture configuration assignments and response APIs as review candidates. Record which runtime setting, response header or observed failure would confirm the candidate.",
    "examples": [
        {
            "title": "Reflected XSS",
            "intent": "User input echoed into HTML unescaped runs as script -- a dynamic scan watches the alert fire.",
            "languages": [
                {"name": "JavaScript", "slug": "javascript", "code": read_snippet("common-defects/runtime-integration-flaws/reflected-xss/example.js"),
                 "explanation": "A dynamic scan submits <script> and watches it execute -- a defect invisible in a static read of one function. Escape untrusted data on output.",
                 "output": "raw:     <script>alert(1)</script> runs\nescaped: shown as literal text"},
            ],
        },
        {
            "title": "Crash Under Malformed Input -> DoS",
            "intent": "An unbounded, unvalidated parameter is a denial-of-service waiting to be fuzzed.",
            "languages": [
                {"name": "Python", "slug": "python", "code": read_snippet("common-defects/runtime-integration-flaws/crash-under-malformed-input-dos/example.py"),
                 "explanation": "DAST fuzzes the endpoint and finds inputs that crash or hang it. Validate and bound every parameter -- software that crashes becomes a Denial of Service.",
                 "output": "naive:   'abc' -> 500; huge n -> hung worker\nbounded: a clean 400, work stays cheap"},
            ],
        },
        {
            "title": "Security Misconfiguration",
            "intent": "Verbose errors and permissive defaults shipped to production are exposures a scanner finds at the perimeter.",
            "languages": [
                {"name": "JavaScript", "slug": "javascript", "code": read_snippet("common-defects/runtime-integration-flaws/security-misconfiguration/example.js"),
                 "explanation": "Misconfiguration is what DAST catches at the perimeter: verbose errors leak internals and wildcard CORS invites abuse. Ship hardened defaults.",
                 "output": "open:   stack traces + any-origin requests\nlocked: generic errors, allowlisted origins"},
                {"name": "HCL", "slug": "hcl", "code": read_snippet("common-defects/runtime-integration-flaws/security-misconfiguration/example.tf"),
                 "explanation": "Infrastructure misconfiguration is the same defect at the cloud layer -- a public bucket is a runtime exposure a config scan or DAST will flag.",
                 "output": "public-read: objects exposed to the internet\nprivate:     access only via explicit grants"},
            ],
        },
    ],
}
