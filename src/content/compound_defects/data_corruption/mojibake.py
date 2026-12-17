from ...snippet_loader import read_snippet

RECIPE = {
    "title": "Encoding / Charset Corruption (Mojibake)",
    "slug": "mojibake",
    "intent": "Bytes written in one charset and read back assuming another corrupt the stored text permanently.",
    "ingredients": ["file-network-access", "version-library-mismanagement"],
    "cwes": [
        {"id": "CWE-176", "name": "Improper Handling of Unicode Encoding", "url": "https://cwe.mitre.org/data/definitions/176.html", "role": "base", "from": "file-network-access"},
        {"id": "CWE-172", "name": "Encoding Error", "url": "https://cwe.mitre.org/data/definitions/172.html", "role": "compound"},
    ],
    "languages": [
        {"name": "Python", "slug": "python", "code": read_snippet("compound-defects/data-corruption/mojibake/example.py"),
         "explanation": "Relying on a default encoding that differs across versions and hosts means bytes written as one charset are decoded as another. The text is corrupted in place -- permanently -- and the damage compounds on each re-save.",
         "output": "mojibake: 'Jose' with an accent reads back garbled, then worse\npinned:   utf-8 on both ends -- bytes survive the round-trip"},
    ],
}
