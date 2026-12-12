from ..snippet_loader import read_snippet

LESSON = {
    "slug": "pointer-mismanagement",
    "cwes": [
        {"id": "CWE-476", "name": "NULL Pointer Dereference", "url": "https://cwe.mitre.org/data/definitions/476.html"},
        {"id": "CWE-416", "name": "Use After Free", "url": "https://cwe.mitre.org/data/definitions/416.html"},
        {"id": "CWE-415", "name": "Double Free", "url": "https://cwe.mitre.org/data/definitions/415.html"},
    ],
    "name": "Pointer Mismanagement",
    "tagline": "dangling, double-freed, used-after-free",
    "essence": "A reference outlives its storage, loses its referent, or stays bound to a retired live object.",
    "description": "Pointer and reference mismanagement spans three distinct lifetime failures: pointers into freed or released storage (native use-after-free, double-free, detached ArrayBuffer, released memoryview), missing referents (nil map lookups, expired weak handles), and live objects that no longer represent the owner's current state (such as a Go element pointer keeping an old slice backing array alive after append, or parameter rebinding in Go, JavaScript, TypeScript, and Python leaving callers bound to the old object).",
    "examples": [
        {
            "title": "Use-After-Free & Double-Free",
            "intent": "Freed memory is still pointed at, then read, written, or freed a second time.",
            "languages": [
                {"name": "C", "slug": "c", "code": read_snippet("shared-state/pointer-mismanagement/use-after-free-double-free/example.c"),
                 "explanation": "Roughly 70% of serious CVEs are memory-safety bugs like these. Nulling after free turns silent corruption into a loud crash.",
                 "output": "raw:    use-after-free -> exploitable corruption\np=NULL: later use -> immediate, debuggable crash"},
                {"name": "Rust", "slug": "rust", "code": read_snippet("shared-state/pointer-mismanagement/use-after-free-double-free/example.rs"),
                 "explanation": "The compiler tracks who owns each value and frees it exactly once, at the end of scope. Use-after-free cannot be written.",
                 "output": "use-after-move: rejected at compile time\nborrow &str:    no ownership taken, no double-free"},
            ],
        },
        {
            "title": "Dangling Returns (String vs &str)",
            "intent": "Returning a reference to a local hands back a pointer to memory that just died.",
            "languages": [
                {"name": "Rust", "slug": "rust", "code": read_snippet("shared-state/pointer-mismanagement/dangling-returns-string-vs-str/example.rs"),
                 "explanation": "An owned String moves out to the caller; a borrowed &str into a local cannot outlive it, and the borrow checker says so.",
                 "output": "borrow of local: rejected (would dangle)\nowned String:    caller owns it, no dangling"},
                {"name": "C", "slug": "c", "code": read_snippet("shared-state/pointer-mismanagement/dangling-returns-string-vs-str/example.c"),
                 "explanation": "C will happily return &buf; the pointer dangles the instant the frame is popped. strdup gives the caller something that actually lives.",
                 "output": "stack return: dangling pointer, garbage on read\nstrdup:       valid until the caller free()s it"},
            ],
        },
    ],
}
