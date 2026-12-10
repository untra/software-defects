from ..snippet_loader import read_snippet

LESSON = {
    "slug": "impure-functions",
    "cwes": [
        {"id": "CWE-330", "name": "Use of Insufficiently Random Values", "url": "https://cwe.mitre.org/data/definitions/330.html"},
        {"id": "CWE-338", "name": "Use of Cryptographically Weak Pseudo-Random Number Generator (PRNG)", "url": "https://cwe.mitre.org/data/definitions/338.html"},
        {"id": "CWE-374", "name": "Passing Mutable Objects to an Untrusted Method", "url": "https://cwe.mitre.org/data/definitions/374.html"},
        {"id": "CWE-1108", "name": "Excessive Reliance on Global Variables", "url": "https://cwe.mitre.org/data/definitions/1108.html"},
    ],
    "name": "Impure Functions",
    "tagline": "hidden inputs, hidden effects",
    "essence": "A function whose result depends on more than its arguments cannot be trusted or tested.",
    "description": "Randomness, global reads, and arguments mutated in place make a call's behavior depend on \u2014 and change \u2014 the world around it.",
    "examples": [
        {
            "title": "Previewing an Occurrence",
            "intent": "Two previews of one flag should return the same position.",
            "languages": [
                {"name": "Go", "slug": "go", "code": read_snippet("mutated-state/impure-functions/previewing-an-occurrence/example.go"),
                 "explanation": "Read the current position by value when previewing. Advance the stored position only when consuming the argument.",
                 "output": "mutating preview: 1 2 2\nread-only preview: 1 1 0"},
                {"name": "Python", "slug": "python", "code": read_snippet("mutated-state/impure-functions/previewing-an-occurrence/example.py"),
                 "explanation": "Read the current position by value when previewing. Advance the stored position only when consuming the argument.",
                 "output": "mutating preview: 1 2 2\nread-only preview: 1 1 0"},
                {"name": "TypeScript", "slug": "typescript", "code": read_snippet("mutated-state/impure-functions/previewing-an-occurrence/example.ts"),
                 "explanation": "Read the current position by value when previewing. Advance the stored position only when consuming the argument.",
                 "output": "mutating preview: 1 2 2\nread-only preview: 1 1 0"},
                {"name": "JavaScript", "slug": "javascript", "code": read_snippet("mutated-state/impure-functions/previewing-an-occurrence/example.js"),
                 "explanation": "Read the current position by value when previewing. Advance the stored position only when consuming the argument.",
                 "output": "mutating preview: 1 2 2\nread-only preview: 1 1 0"},
                {"name": "Rust", "slug": "rust", "code": read_snippet("mutated-state/impure-functions/previewing-an-occurrence/example.rs"),
                 "explanation": "Read the current position by value when previewing. Advance the stored position only when consuming the argument.",
                 "output": "mutating preview: 1 2 2\nread-only preview: 1 1 0"},
            ],
        },
        {
            "title": "Nondeterministic Randomness",
            "intent": "A function that reaches for a random source gives a different answer on every run.",
            "languages": [
                {"name": "Python", "slug": "python", "code": read_snippet("mutated-state/impure-functions/nondeterministic-randomness/example.py"),
                 "explanation": "Injecting rng makes randomness reproducible: seed it in tests, use a real source in production.",
                 "output": "impure: roll() differs each run\npure:   roll(Random(42)) is always the same"},
                {"name": "Solidity", "slug": "solidity", "code": read_snippet("mutated-state/impure-functions/nondeterministic-randomness/example.sol"),
                 "explanation": "On-chain, time and entropy are public and miner-influenced. Money bugs here are irreversible \u2014 fintech at scale means no backsies.",
                 "output": "bad:   miners can steer block.timestamp to win\nright: VRF gives entropy nobody can predict"},
            ],
        },
        {
            "title": "Mutating Your Arguments",
            "intent": "A function that edits the value passed in changes the caller's world behind its back.",
            "languages": [
                {"name": "JavaScript", "slug": "javascript", "code": read_snippet("mutated-state/impure-functions/mutating-your-arguments/example.js"),
                 "explanation": "Array.sort sorts in place and returns the same array. Spread into a fresh array so the caller's data is untouched.",
                 "output": "mutating: data becomes [3, 2, 1]\npure:     data stays [3, 1, 2]"},
                {"name": "Python", "slug": "python", "code": read_snippet("mutated-state/impure-functions/mutating-your-arguments/example.py"),
                 "explanation": "list.sort() mutates in place; sorted() returns a new list and leaves the argument alone.",
                 "output": "mutating: data becomes [1, 2, 3]\npure:     data stays [3, 1, 2]"},
            ],
        },
    ],
}
