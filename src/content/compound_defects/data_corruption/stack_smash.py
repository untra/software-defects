from ...snippet_loader import read_snippet

RECIPE = {
    "title": "Stack Smash via Unbounded Recursion",
    "slug": "stack-smash",
    "intent": "Recursion depth driven by attacker-shaped nested input runs off the stack and corrupts adjacent memory.",
    "ingredients": ["stack-overflow", "unconstrained-inputs"],
    "cwes": [
        {"id": "CWE-400", "name": "Uncontrolled Resource Consumption", "url": "https://cwe.mitre.org/data/definitions/400.html", "role": "base", "from": "unconstrained-inputs"},
        {"id": "CWE-674", "name": "Uncontrolled Recursion", "url": "https://cwe.mitre.org/data/definitions/674.html", "role": "base", "from": "stack-overflow"},
        {"id": "CWE-787", "name": "Out-of-bounds Write", "url": "https://cwe.mitre.org/data/definitions/787.html", "role": "compound"},
    ],
    "languages": [
        {"name": "C", "slug": "c", "code": read_snippet("compound-defects/data-corruption/stack-smash/example.c"),
         "explanation": "Each recursive call adds a frame; input nested deeper than the stack allows runs off the end. Unlike a managed runtime's clean error, in C the overrun corrupts whatever lies past the stack -- a durable, exploitable memory bug. Bound the nesting depth at the boundary.",
         "output": "unbounded: deep nesting overruns the stack -> memory corruption / crash\nbounded:   input past MAX_DEPTH rejected before recursing"},
    ],
}
