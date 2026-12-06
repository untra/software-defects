from ..snippet_loader import read_snippet

LESSON = {
    "slug": "var-let-mut",
    "cwes": [
        {"id": "CWE-457", "name": "Use of Uninitialized Variable", "url": "https://cwe.mitre.org/data/definitions/457.html"},
        {"id": "CWE-563", "name": "Assignment to Variable without Use", "url": "https://cwe.mitre.org/data/definitions/563.html"},
    ],
    "name": "var / let / mut Declarations",
    "tagline": "mutable bindings that drift out from under you",
    "essence": "A binding you can reassign is a binding the next reader cannot trust.",
    "description": "Reassignable variables and secretly-shared defaults let state change between reads, so the value you assume is rarely the value you hold.",
    "examples": [
        {
            "title": "Reassignment You Can't Trust",
            "intent": "A binding you can reassign can change between the moment a callback captures it and the moment it runs.",
            "languages": [
                {"name": "JavaScript", "slug": "javascript", "code": read_snippet("mutated-state/var-let-mut/reassignment-you-can-t-trust/example.js"),
                 "explanation": "A closure captures the variable, not a snapshot. Reassigning let later silently changes what the callback sees.",
                 "output": "let:   callback saves the reloaded config\nconst: callback saves the config it was given"},
                {"name": "Rust", "slug": "rust", "code": read_snippet("mutated-state/var-let-mut/reassignment-you-can-t-trust/example.rs"),
                 "explanation": "Immutability is the default; mut is a keyword you must type and a reviewer can grep for.",
                 "output": "without mut: reassignment refused at compile time\nwith mut:   permitted, but explicit and auditable"},
            ],
        },
        {
            "title": "var Hoisting & Scope Leak",
            "intent": "var ignores block scope and hoists to the top of the function, so a name leaks past where you declared it.",
            "languages": [
                {"name": "JavaScript", "slug": "javascript", "code": read_snippet("mutated-state/var-let-mut/var-hoisting-scope-leak/example.js"),
                 "explanation": "var hoists to the function top, so i outlives the loop. let keeps the binding inside the block where it belongs.",
                 "output": "var: returns the leaked counter, even after the loop\nlet: i does not exist outside the loop"},
                {"name": "Python", "slug": "python", "code": read_snippet("mutated-state/var-let-mut/var-hoisting-scope-leak/example.py"),
                 "explanation": "After a for-loop the loop variable keeps its final value. Relying on that leaked binding hides intent.",
                 "output": "leak:  prints the last-seen row, not necessarily a 'done' one\nright: 'last' is exactly the row you searched for"},
            ],
        },
    ],
}
