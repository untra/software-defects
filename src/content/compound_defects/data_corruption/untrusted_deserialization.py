from ...snippet_loader import read_snippet

RECIPE = {
    "title": "Untrusted Deserialization Across a Boundary",
    "slug": "untrusted-deserialization",
    "intent": "Deserializing bytes that crossed a trust boundary turns a payload into live objects.",
    "ingredients": ["file-network-access", "insecure-deserialization"],
    "cwes": [
        {"id": "CWE-345", "name": "Insufficient Verification of Data Authenticity", "url": "https://cwe.mitre.org/data/definitions/345.html", "role": "base", "from": "file-network-access"},
        {"id": "CWE-913", "name": "Improper Control of Dynamically-Managed Code Resources", "url": "https://cwe.mitre.org/data/definitions/913.html", "role": "base", "from": "insecure-deserialization"},
        {"id": "CWE-502", "name": "Deserialization of Untrusted Data", "url": "https://cwe.mitre.org/data/definitions/502.html", "role": "compound"},
    ],
    "languages": [
        {"name": "Python", "slug": "python", "code": read_snippet("compound-defects/data-corruption/untrusted-deserialization/example.py"),
         "explanation": "Untrusted input (unstructured) arriving over the network (shared boundary) executes during load. The corruption is the foreign object graph now inside your process.",
         "output": "pickle: a crafted payload runs code during load\njson:   inert data; validated before use"},
    ],
}
