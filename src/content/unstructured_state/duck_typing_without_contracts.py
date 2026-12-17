from ..snippet_loader import read_snippet

LESSON = {
    "slug": "duck-typing-without-contracts",
    "cwes": [
        {"id": "CWE-843", "name": "Access of Resource Using Incompatible Type ('Type Confusion')", "url": "https://cwe.mitre.org/data/definitions/843.html"},
        {"id": "CWE-20", "name": "Improper Input Validation", "url": "https://cwe.mitre.org/data/definitions/20.html"},
    ],
    "name": "Duck Typing Without Contracts",
    "tagline": "if it quacks \u2014 until it doesn't",
    "essence": "A value is used as if it has a shape no one ever guaranteed it has.",
    "description": "Duck typing is convenient until the duck is missing a method. Without an explicit contract \u2014 a protocol, an interface, an abstract base \u2014 'it probably has .save()' is a runtime gamble that pays off until the one caller that passes something almost-compatible.",
    "examples": [
        {
            "title": "The Duck That Couldn't",
            "intent": "If it quacks like a duck, we assume it flies like one, and then it doesn't.",
            "languages": [
                {"name": "Python", "slug": "python", "code": read_snippet("unstructured-state/duck-typing-without-contracts/the-duck-that-couldn-t/example.py"),
                 "explanation": "Duck typing accepts anything until it reaches the one method the substitute lacks. The contract was implicit, so nothing flagged the mismatch.",
                 "output": "real file: ok\nStringIO:  AttributeError: 'fileno'"},
                {"name": "Ruby", "slug": "ruby", "code": read_snippet("unstructured-state/duck-typing-without-contracts/the-duck-that-couldn-t/example.rb"),
                 "explanation": "Nothing declared that collection must be enumerable. The assumption surfaces as a NoMethodError deep inside the method.",
                 "output": "total([1,2,3]) -> 6\ntotal(42)      -> NoMethodError: reduce"},
            ],
        },
        {
            "title": "Give the Duck a Contract",
            "intent": "An explicit protocol turns 'probably has the method' into a checkable guarantee.",
            "languages": [
                {"name": "Python", "slug": "python", "code": read_snippet("unstructured-state/duck-typing-without-contracts/give-the-duck-a-contract/example.py"),
                 "explanation": "typing.Protocol keeps duck typing's flexibility but makes the expected shape explicit and statically checkable.",
                 "output": "with .save():    type-checks, runs\nwithout .save(): mypy error before runtime"},
                {"name": "Go", "slug": "go", "code": read_snippet("unstructured-state/duck-typing-without-contracts/give-the-duck-a-contract/example.go"),
                 "explanation": "Go's interfaces are duck typing checked at compile time: the shape is named, and conformance is verified before the program runs.",
                 "output": "implements Saver: compiles\nmissing Save():   compile error"},
            ],
        },
    ],
}
