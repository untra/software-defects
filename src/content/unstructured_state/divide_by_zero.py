from ..snippet_loader import read_snippet

LESSON = {
    "slug": "divide-by-zero",
    "cwes": [
        {"id": "CWE-369", "name": "Divide By Zero", "url": "https://cwe.mitre.org/data/definitions/369.html"},
        {"id": "CWE-682", "name": "Incorrect Calculation", "url": "https://cwe.mitre.org/data/definitions/682.html"},
    ],
    "name": "Divide by Zero",
    "tagline": "an unconstrained denominator",
    "essence": "Nothing stops the divisor from being zero until the program meets it.",
    "description": "A division is a promise that the denominator is non-zero, and the type system rarely keeps that promise. Integer division throws, floats quietly yield Infinity or NaN, and either way an unvalidated input poisons everything downstream.",
    "examples": [
        {
            "title": "Ohm's Law, Unguarded",
            "intent": "Ohm's law rearranged: I = V / R. Nothing stops R from being zero until the program meets it.",
            "languages": [
                {"name": "Python", "slug": "python", "code": read_snippet("unstructured-state/divide-by-zero/ohm-s-law-unguarded/example.py"),
                 "explanation": "The denominator is unconstrained input. Validate it at the boundary instead of trusting the caller.",
                 "output": "current(5, 0) -> ZeroDivisionError\nguarded     -> ValueError('resistance must be non-zero')"},
                {"name": "JavaScript", "slug": "javascript", "code": read_snippet("unstructured-state/divide-by-zero/ohm-s-law-unguarded/example.js"),
                 "explanation": "Worse than a crash: JS yields Infinity/NaN that quietly poison every later calculation.",
                 "output": "5/0 -> Infinity (no error)\ncurrent(5,0) -> { ok: false, error: 'r is zero' }"},
                {"name": "Rust", "slug": "rust", "code": read_snippet("unstructured-state/divide-by-zero/ohm-s-law-unguarded/example.rs"),
                 "explanation": "Result<T, E> makes the caller acknowledge the failure path. The unhappy case cannot be forgotten.",
                 "output": "current(5.0, 0.0) -> Err(\"resistance is zero\")\nhandled by match, never ignored"},
            ],
        },
        {
            "title": "Averages Over an Empty Collection",
            "intent": "Every average divides by a count, and the count is zero exactly when you forgot to check.",
            "languages": [
                {"name": "Python", "slug": "python", "code": read_snippet("unstructured-state/divide-by-zero/averages-over-an-empty-collection/example.py"),
                 "explanation": "An empty list is a perfectly valid input; the division is what's invalid. Decide what 'the average of nothing' means at the boundary.",
                 "output": "average([]) -> ZeroDivisionError\nguarded   -> None"},
                {"name": "JavaScript", "slug": "javascript", "code": read_snippet("unstructured-state/divide-by-zero/averages-over-an-empty-collection/example.js"),
                 "explanation": "JS won't throw; it returns NaN, which compares false against everything and quietly corrupts charts, sums, and thresholds.",
                 "output": "mean([]) -> NaN (no error)\nguarded  -> { ok: false }"},
            ],
        },
    ],
}
