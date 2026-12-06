from ...snippet_loader import read_snippet

RECIPE = {
    "title": "Schema-Drift on Load: Old Payload Sets Unexpected Attributes",
    "slug": "schema-drift-on-load",
    "intent": "A record serialized by an older class version is rehydrated by a mixin/ORM that blindly sets whatever attributes the payload names -- so a renamed or dropped field lands on the new object and a later access breaks.",
    "ingredients": ["macro-mixin-misuse", "insecure-deserialization"],
    "cwes": [
        {"id": "CWE-502", "name": "Deserialization of Untrusted Data", "url": "https://cwe.mitre.org/data/definitions/502.html", "role": "base", "from": "insecure-deserialization"},
        {"id": "CWE-915", "name": "Improperly Controlled Modification of Dynamically-Determined Object Attributes", "url": "https://cwe.mitre.org/data/definitions/915.html", "role": "compound"},
    ],
    "languages": [
        {"name": "Python", "slug": "python", "code": read_snippet("compound-defects/runtime-errors/schema-drift-on-load/example.py"),
         "explanation": "Blindly splatting a deserialized dict onto an object (CWE-502 feeding mass-assignment, CWE-915) couples your data to whatever schema wrote it; after a field is renamed across versions, old payloads set unexpected attributes and omit current ones, so a downstream access fails. The contract that drifted is the schema version between writer and reader. Migrate by version and assign only allow-listed fields.",
         "output": "drifted: old rows leave .address unset (+ a stale .addr) -> AttributeError\nright: versioned migration + field allow-list -> every object is current-shape"},
    ],
}
