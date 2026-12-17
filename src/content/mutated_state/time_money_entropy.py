from ..snippet_loader import read_snippet

LESSON = {
    "slug": "time-money-entropy",
    "cwes": [
        {"id": "CWE-330", "name": "Use of Insufficiently Random Values", "url": "https://cwe.mitre.org/data/definitions/330.html"},
        {"id": "CWE-340", "name": "Generation of Predictable Numbers or Identifiers", "url": "https://cwe.mitre.org/data/definitions/340.html"},
        {"id": "CWE-1339", "name": "Insufficient Precision or Accuracy of a Real Number", "url": "https://cwe.mitre.org/data/definitions/1339.html"},
        {"id": "CWE-682", "name": "Incorrect Calculation", "url": "https://cwe.mitre.org/data/definitions/682.html"},
    ],
    "name": "Time, Money & Entropy",
    "tagline": "reading the clock, the coin, and the dice",
    "essence": "A function that consults wall-clock time or money in floats answers differently every call.",
    "description": "Hidden inputs from the outside world \u2014 the system clock and floating-point money \u2014 make the same call return a different answer each time.",
    "examples": [
        {
            "title": "Reading the Wall Clock",
            "intent": "A function that calls the clock can never be replayed; its answer depends on when you ran it.",
            "languages": [
                {"name": "JavaScript", "slug": "javascript", "code": read_snippet("mutated-state/time-money-entropy/reading-the-wall-clock/example.js"),
                 "explanation": "Pass the clock in as an argument. Now the function is deterministic and trivially testable.",
                 "output": "impure: greeting() flips at noon, untestable\npure:   greet(9) is always 'Good morning'"},
                {"name": "Python", "slug": "python", "code": read_snippet("mutated-state/time-money-entropy/reading-the-wall-clock/example.py"),
                 "explanation": "datetime.now() is both nondeterministic and timezone-naive. Injecting an aware 'now' fixes correctness and testability at once.",
                 "output": "impure: result depends on server clock & locale\npure:   pass a fixed 'now' to test any moment"},
            ],
        },
        {
            "title": "Money in Floating Point",
            "intent": "Binary floats cannot represent most decimals, so currency math drifts by pennies.",
            "languages": [
                {"name": "JavaScript", "slug": "javascript", "code": read_snippet("mutated-state/time-money-entropy/money-in-floating-point/example.js"),
                 "explanation": "Floats round in binary, so decimals accumulate error. Store money as integer cents and only divide when displaying.",
                 "output": "float: 0.1 + 0.2 = 0.30000000000000004\ncents: 10 + 20 = 30 -> \"$0.30\""},
                {"name": "Python", "slug": "python", "code": read_snippet("mutated-state/time-money-entropy/money-in-floating-point/example.py"),
                 "explanation": "Decimal does base-10 arithmetic, so currency values stay exact. Never let user-facing money live in a binary float.",
                 "output": "float:   0.30000000000000004\nDecimal: 0.3"},
            ],
        },
    ],
}
