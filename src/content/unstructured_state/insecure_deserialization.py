from ..snippet_loader import read_snippet

LESSON = {
    "slug": "insecure-deserialization",
    "cwes": [
        {"id": "CWE-502", "name": "Deserialization of Untrusted Data", "url": "https://cwe.mitre.org/data/definitions/502.html"},
        {"id": "CWE-915", "name": "Improperly Controlled Modification of Dynamically-Determined Object Attributes", "url": "https://cwe.mitre.org/data/definitions/915.html"},
        {"id": "CWE-913", "name": "Improper Control of Dynamically-Managed Code Resources", "url": "https://cwe.mitre.org/data/definitions/913.html"},
        {"id": "CWE-20", "name": "Improper Input Validation", "url": "https://cwe.mitre.org/data/definitions/20.html"},
    ],
    "name": "Insecure Deserialization",
    "tagline": "untrusted bytes become live objects",
    "essence": "Hydrating untrusted input straight into live objects runs code and sets state the caller never wrote.",
    "description": "Deserialization is the purest form of consuming unknown input as state: bytes you did not create become objects with behavior. Native formats can execute code on the way in (chaining to RCE, CWE-94/78), and even 'safe' formats over-assign attributes the caller never meant to expose.",
    "examples": [
        {
            "title": "Hydrating Untrusted Bytes",
            "intent": "A native deserializer reconstructs objects \u2014 and can run their code \u2014 before any of your logic sees the data.",
            "languages": [
                {"name": "Python", "slug": "python", "code": read_snippet("unstructured-state/insecure-deserialization/hydrating-untrusted-bytes/example.py"),
                 "explanation": "pickle.loads will execute an object's __reduce__ as it rebuilds it, so loading attacker bytes is arbitrary code execution. Parse a data-only format and validate against a schema instead.",
                 "output": "pickle: __reduce__ runs -> shell command\nschema: bad shape -> ValidationError, no code"},
                {"name": "Java", "slug": "java", "code": read_snippet("unstructured-state/insecure-deserialization/hydrating-untrusted-bytes/example.java"),
                 "explanation": "Java's native readObject instantiates whatever the stream names, letting gadget chains reach dangerous code. Avoid native serialization for untrusted data; bind a known type from a data format.",
                 "output": "readObject: gadget chain -> code execution\nreadValue:  bound to Order.class only"},
            ],
        },
        {
            "title": "Over-Permissive Hydration",
            "intent": "Splatting raw input onto an object sets fields the caller never intended \u2014 like a privilege flag.",
            "languages": [
                {"name": "Ruby", "slug": "ruby", "code": read_snippet("unstructured-state/insecure-deserialization/over-permissive-hydration/example.rb"),
                 "explanation": "Handing the whole params hash to a model lets a caller set any attribute, including admin. An allowlist (strong params) makes the writable set explicit.",
                 "output": "mass assign: admin: true -> account escalated\nallowlist:   only name/email accepted"},
                {"name": "JavaScript", "slug": "javascript", "code": read_snippet("unstructured-state/insecure-deserialization/over-permissive-hydration/example.js"),
                 "explanation": "Object.assign with raw req.body lets the client overwrite any property, including role. Destructure the known-safe fields and assign only those.",
                 "output": "assign body: role -> 'admin' (overwritten)\npick fields: role unchanged, name/email set"},
            ],
        },
    ],
}
