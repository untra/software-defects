from ...snippet_loader import read_snippet

RECIPE = {
    "title": "Divide-by-Zero from an Empty Aggregate",
    "slug": "divide-by-zero-empty",
    "intent": "An average over input that can be empty drives the denominator to zero.",
    "ingredients": ["var-let-mut", "divide-by-zero"],
    "cwes": [
        {"id": "CWE-682", "name": "Incorrect Calculation", "url": "https://cwe.mitre.org/data/definitions/682.html", "role": "base", "from": "divide-by-zero"},
        {"id": "CWE-369", "name": "Divide By Zero", "url": "https://cwe.mitre.org/data/definitions/369.html", "role": "compound"},
        {"id": "CWE-754", "name": "Improper Check for Unusual or Exceptional Conditions", "url": "https://cwe.mitre.org/data/definitions/754.html", "role": "compound"},
    ],
    "languages": [
        {"name": "Python", "slug": "python", "code": read_snippet("compound-defects/runtime-errors/divide-by-zero-empty/example.py"),
         "explanation": "A mutable count fed straight into a division blows up the moment the input is empty -- a case dev data never had. The crash reads as a divide-by-zero, but the root is the unchecked exceptional condition.",
         "output": "bug:   ZeroDivisionError: division by zero on an empty list\nright: empty input yields 0.0, not a 500"},
    ],
}
