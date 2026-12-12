from ..snippet_loader import read_snippet

LESSON = {
    "slug": "index-out-of-bounds",
    "cwes": [
        {"id": "CWE-125", "name": "Out-of-bounds Read", "url": "https://cwe.mitre.org/data/definitions/125.html"},
        {"id": "CWE-787", "name": "Out-of-bounds Write", "url": "https://cwe.mitre.org/data/definitions/787.html"},
        {"id": "CWE-129", "name": "Improper Validation of Array Index", "url": "https://cwe.mitre.org/data/definitions/129.html"},
        {"id": "CWE-193", "name": "Off-by-one Error", "url": "https://cwe.mitre.org/data/definitions/193.html",
         "applies_when": "An inclusive upper bound accepts the first position beyond the list."},
    ],
    "name": "Index Out of Bounds & Missing Keys",
    "tagline": "reaching for something that isn't there",
    "essence": "An index or key is assumed present; the structure never promised it.",
    "description": "Arrays, dictionaries, and parsed payloads get reached into positionally, on faith. The slot is empty, the key absent, the array shorter than assumed, and the access fails far from the bad assumption.",
    "examples": [
        {
            "title": "The Missing Key",
            "intent": "Reaching into a structure for something that isn't there \u2014 a key, an array slot, a JSON field.",
            "languages": [
                {"name": "Python", "slug": "python", "code": read_snippet("unstructured-state/index-out-of-bounds/the-missing-key/example.py"),
                 "explanation": "A literal lookup assumes a shape the data never promised. .get() turns a crash into a value you can handle.",
                 "output": "ages['Michael'] -> KeyError\nages.get('Michael') -> None"},
                {"name": "JavaScript", "slug": "javascript", "code": read_snippet("unstructured-state/index-out-of-bounds/the-missing-key/example.js"),
                 "explanation": "Each dot and index is an assumption about a payload you didn't build. Optional chaining plus a type check makes the contract explicit.",
                 "output": "unchecked: TypeError: Cannot read '0' of undefined\nchecked:   throws 'bad event shape' with context"},
                {"name": "Ruby", "slug": "ruby", "code": read_snippet("unstructured-state/index-out-of-bounds/the-missing-key/example.rb"),
                 "explanation": "Index 1 is assumed present and assumed a String. .to_s makes the type safe; a real HTML parser makes the whole thing safe.",
                 "output": "raw:      NoMethodError on nil[1]\nto_s:     false (no crash)"},
            ],
        },
        {
            "title": "The Empty-Collection Edge",
            "intent": "first(), last(), and [0] all assume the collection has a first element.",
            "languages": [
                {"name": "Python", "slug": "python", "code": read_snippet("unstructured-state/index-out-of-bounds/the-empty-collection-edge/example.py"),
                 "explanation": "Negative indexing doesn't wrap to safety; [-1] on an empty list throws just like [0] does.",
                 "output": "latest([]) -> IndexError\nguarded    -> None"},
                {"name": "Java", "slug": "java", "code": read_snippet("unstructured-state/index-out-of-bounds/the-empty-collection-edge/example.java"),
                 "explanation": "Optional.get() on an empty Optional throws. orElse / orElseThrow make the empty path a decision, not an accident.",
                 "output": "get() on empty   -> NoSuchElementException\norElse fallback  -> \"(none)\""},
            ],
        },
        {
            "title": "Last valid index",
            "intent": "An inclusive upper bound accepts the first position beyond the list.",
            "languages": [
                {"name": "Python", "slug": "python", "code": read_snippet("unstructured-state/index-out-of-bounds/last-valid-index/example.py"),
                 "explanation": "Each row shows the input, the faulty result, and the corrected result.",
                 "output": "2 c c\n3 IndexError rejected"},
            ],
        },
    ],
}
