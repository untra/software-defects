from ..snippet_loader import read_snippet

LESSON = {
    "slug": "increment-decrement-operators",
    "cwes": [
        {"id": "CWE-190", "name": "Integer Overflow or Wraparound", "url": "https://cwe.mitre.org/data/definitions/190.html"},
        {"id": "CWE-191", "name": "Integer Underflow (Wrap or Wraparound)", "url": "https://cwe.mitre.org/data/definitions/191.html"},
        {"id": "CWE-680", "name": "Integer Overflow to Buffer Overflow", "url": "https://cwe.mitre.org/data/definitions/680.html"},
        {"id": "CWE-758", "name": "Reliance on Undefined, Unspecified, or Implementation-Defined Behavior", "url": "https://cwe.mitre.org/data/definitions/758.html"},
        {"id": "CWE-193", "name": "Off-by-one Error", "url": "https://cwe.mitre.org/data/definitions/193.html"},
    ],
    "name": "++ / -- & Integer Overflow",
    "tagline": "bump a number past the edge and it wraps",
    "essence": "Pre- versus post-increment hides off-by-one and double-counting; bump a fixed-width integer past its max and it silently wraps to the bottom.",
    "description": "The ++ and -- operators fold a read, a write, and a value into one token \u2014 and the value they hand back is not always the one you expect. Push a bounded integer one step too far and it doesn't overflow upward, it wraps: MAX + 1 becomes MIN, and a wrapped length or index can chain straight into a buffer overflow.",
    "examples": [
        {
            "title": "Pre- vs Post-Increment",
            "intent": "i++ yields the old value and ++i the new one, so using the result inline changes what gets stored.",
            "languages": [
                {"name": "Java", "slug": "java", "code": read_snippet("mutated-state/increment-decrement-operators/pre-vs-post-increment/example.java"),
                 "explanation": "i = i++ evaluates i++ to the old value, bumps i, then overwrites it with the saved old value. The increment is lost.",
                 "output": "i++  -> a = 0, i = 1\ni = i++ -> i = 0  (no change!)\n++i  -> b = 2"},
                {"name": "JavaScript", "slug": "javascript", "code": read_snippet("mutated-state/increment-decrement-operators/pre-vs-post-increment/example.js"),
                 "explanation": "Post-increment is fine when the bump stands alone, but combining it with the value it returns hides an off-by-one.",
                 "output": "arr = ['a', 'b']\nlog: '0 then 1'"},
            ],
        },
        {
            "title": "Undefined Evaluation Order",
            "intent": "Mutating the same variable twice in one expression has no defined order in C \u2014 it is undefined behavior.",
            "languages": [
                {"name": "C", "slug": "c", "code": read_snippet("mutated-state/increment-decrement-operators/undefined-evaluation-order/example.c"),
                 "explanation": "Between sequence points C lets the compiler order sub-expressions freely. Two updates to i in one expression is UB, not just unclear.",
                 "output": "UB: result varies by compiler / flags\nright: deterministic, one step at a time"},
                {"name": "Python", "slug": "python", "code": read_snippet("mutated-state/increment-decrement-operators/undefined-evaluation-order/example.py"),
                 "explanation": "By omitting ++/--, Python forces the read-modify-write to be a visible statement, sidestepping the whole class of bugs.",
                 "output": "i += 1 -> i = 1\nnums   -> [1, 2, 3, 4]"},
            ],
        },
        {
            "title": "Wraparound at the Boundary",
            "intent": "A fixed-width integer has a ceiling; one bump past it wraps to the floor — and a wrapped size can become a buffer overflow.",
            "languages": [
                {"name": "C", "slug": "c", "code": read_snippet("mutated-state/increment-decrement-operators/wraparound-at-the-boundary/example.c"),
                 "explanation": "Wraparound turns a big number into a small one, so the allocation is sized from the wrapped value while the copy uses the real one. Widen the type and range-check before allocating.",
                 "output": "wrap:  len wraps small -> heap overflow on memcpy\nguard: oversize input rejected before malloc"},
                {"name": "Java", "slug": "java", "code": read_snippet("mutated-state/increment-decrement-operators/wraparound-at-the-boundary/example.java"),
                 "explanation": "Java's int wraps on overflow instead of throwing, so a bad sum sails on as a negative. Math.addExact makes the overflow an exception; the (high - low) form avoids it entirely.",
                 "output": "wrap:    MAX + 1 -> MIN (no error)\naddExact: throws ArithmeticException"},
                {"name": "Rust", "slug": "rust", "code": read_snippet("mutated-state/increment-decrement-operators/wraparound-at-the-boundary/example.rs"),
                 "explanation": "A bare + can panic in debug and wrap in release, so Rust gives named operations: wrapping_, checked_, and overflowing_ each make the intent visible and reviewable.",
                 "output": "checked_add: None -> handled by match\nwrapping_add: 0 (wrap chosen deliberately)"},
            ],
        },
    ],
}
