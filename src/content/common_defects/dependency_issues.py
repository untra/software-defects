from ..snippet_loader import read_snippet

LESSON = {
    "slug": "dependency-issues",
    "cwes": [
        {"id": "CWE-1395", "name": "Dependency on Vulnerable Third-Party Component", "url": "https://cwe.mitre.org/data/definitions/1395.html"},
        {"id": "CWE-1104", "name": "Use of Unmaintained Third Party Components", "url": "https://cwe.mitre.org/data/definitions/1104.html"},
        {"id": "CWE-937", "name": "Using Components with Known Vulnerabilities", "url": "https://cwe.mitre.org/data/definitions/937.html"},
    ],
    "name": "Dependency Issues (SCA)",
    "tagline": "unpinned, unscanned, and unreproducible supply chains",
    "essence": "Code you didn't write still ships in your build -- pin it, lock it, and scan it.",
    "description": "Software Composition Analysis is about the code you depend on: unpinned versions make builds non-reproducible, missing lockfiles let the tree drift, and unscanned dependencies carry known CVEs straight into production.",
    "language_review": "npm and Cargo lock dependency resolutions. Go module selection and checksums serve distinct roles. Maven scopes and Gradle configurations constrain visibility. Python, Ruby and C protections depend on the chosen packaging tool. Terraform provider locks apply to providers.",
    "rule_design": "External evidence. Read the owning manifest, lock data and artifact type. Match actual resolved versions to advisories. A version range alone gives insufficient evidence of drift or vulnerability.",
    "examples": [
        {
            "title": "Pin the Tree",
            "intent": "Caret ranges float to whatever published last; a committed lockfile makes installs byte-identical.",
            "languages": [
                {"name": "JavaScript", "slug": "javascript", "code": read_snippet("common-defects/dependency-issues/pin-the-tree/example.js"),
                 "explanation": "^1.0.0 resolves differently over time. A committed lockfile makes every machine install the same tree -- the cure for 'works on my machine'.",
                 "output": "no lock: two devs, two dependency trees\nnpm ci:  identical install everywhere"},
            ],
        },
        {
            "title": "Pin the Versions (and Scan Them)",
            "intent": "Unpinned requirements drift on every install; pinning freezes the build and lets a scanner check for CVEs.",
            "languages": [
                {"name": "Python", "slug": "python", "code": read_snippet("common-defects/dependency-issues/pin-the-versions-and-scan-them/example.py"),
                 "explanation": "Pinning exact versions freezes the build; an SCA tool (pip-audit, Dependabot) then checks those pins against vulnerability databases.",
                 "output": "unpinned: surprise upgrade breaks prod at 2am\npinned:   reproducible -- and auditable for CVEs"},
            ],
        },
        {
            "title": "Lock the Infrastructure",
            "intent": "Infrastructure dependencies drift too; a committed provider lock keeps applies deterministic.",
            "languages": [
                {"name": "HCL", "slug": "hcl", "code": read_snippet("common-defects/dependency-issues/lock-the-infrastructure/example.tf"),
                 "explanation": "Infrastructure dependencies drift too. A committed provider lock keeps terraform apply reproducible across the team.",
                 "output": "unpinned: provider upgrades silently change infra\nlocked:   plan/apply are deterministic"},
            ],
        },
    ],
}
