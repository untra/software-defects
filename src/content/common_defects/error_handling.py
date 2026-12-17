from ..snippet_loader import read_snippet

LESSON = {
    "slug": "error-handling",
    "cwes": [
        {"id": "CWE-755", "name": "Improper Handling of Exceptional Conditions", "url": "https://cwe.mitre.org/data/definitions/755.html"},
        {"id": "CWE-390", "name": "Detection of Error Condition Without Action", "url": "https://cwe.mitre.org/data/definitions/390.html"},
        {"id": "CWE-391", "name": "Unchecked Error Condition", "url": "https://cwe.mitre.org/data/definitions/391.html"},
        {"id": "CWE-209", "name": "Generation of Error Message Containing Sensitive Information", "url": "https://cwe.mitre.org/data/definitions/209.html"},
    ],
    "name": "Poor Error Handling",
    "tagline": "swallowed failures that surface later as something worse",
    "essence": "An error you ignore becomes a crash, a corruption, or a breach.",
    "description": "Empty catches, ignored return codes, and fail-open defaults turn a small handled error into a silent failure. The deck's lesson lands here: software that crashes becomes a Denial of Service, and a security check that fails open becomes an authorization bypass.",
    "language_review": "Java checked exceptions constrain propagation. Rust Result warns on unused values. Go returns errors explicitly and C APIs often signal failure with a sentinel. Python, Ruby, Kotlin, JS and TS can swallow exceptions in handlers. Preserve the difference between valid empty data and failure.",
    "rule_design": "Local or project analysis. Capture empty JS/TS catch, Python except/pass, Go blank error assignments and Rust result discards. Resolve the called API before judging a discarded status. Follow fallback values to consumers that accept them as success.",
    "examples": [
        {
            "title": "The Empty Catch",
            "intent": "Swallowing an exception turns a clear failure into a confusing one, fifty lines away.",
            "languages": [
                {"name": "JavaScript", "slug": "javascript", "code": read_snippet("common-defects/error-handling/the-empty-catch/example.js"),
                 "explanation": "An empty catch defers the failure to a later, more confusing crash. Either handle the error meaningfully or let it propagate.",
                 "output": "swallow: undefined access crashes elsewhere\nhandle:  a clean 400 at the source"},
                {"name": "Java", "slug": "java", "code": read_snippet("common-defects/error-handling/the-empty-catch/example.java"),
                 "explanation": "Catch-all blocks bury real defects and throw away the stack trace. Catch the narrowest exception you can actually recover from.",
                 "output": "broad:  a logic bug looks like a retry\nnarrow: only the expected failure is handled"},
            ],
        },
        {
            "title": "Ignored Return Codes",
            "intent": "Languages that return errors as values let you discard them -- and the discard is a decision to be surprised later.",
            "languages": [
                {"name": "Go", "slug": "go", "code": read_snippet("common-defects/error-handling/ignored-return-codes/example.go"),
                 "explanation": "Discarding err with _ defers the failure to a nil dereference. Go returns errors as values precisely so you check them at the call site.",
                 "output": "ignored: panic on nil f\nchecked: the failure is handled where it happens"},
                {"name": "C", "slug": "c", "code": read_snippet("common-defects/error-handling/ignored-return-codes/example.c"),
                 "explanation": "In C the only signal is the return value. An unchecked allocation failure becomes silent corruption.",
                 "output": "unchecked: undefined behavior on OOM\nchecked:   a clean error path"},
            ],
        },
        {
            "title": "Fail-Open vs Fail-Closed",
            "intent": "When a security check errors, the safe default is to deny. Fail-open turns an outage into a bypass.",
            "languages": [
                {"name": "Python", "slug": "python", "code": read_snippet("common-defects/error-handling/fail-open-vs-fail-closed/example.py"),
                 "explanation": "When a security check errors, the safe default is to deny. Fail-open turns an outage into an authorization bypass -- the defect becoming a vulnerability.",
                 "output": "fail-open:   verifier down -> everyone is admin\nfail-closed: verifier down -> nobody slips through"},
            ],
        },
    ],
}
