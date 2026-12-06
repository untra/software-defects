LESSON = {
    "slug": "hermetic-failure",
    "name": "Hermetic Failure",
    "tagline": "when a test or import crosses its declared boundary",
    "description": "A non-hermetic test depends on inputs or leaves effects outside its isolation boundary. An imported helper can silently read host preferences, consult the wall clock, contact a service, or reuse a file from a previous run. The test can pass every time on the developer's machine.",
    "essence": "Follow the helper to the resource. Give the test ownership of its directory, clock, environment, and transport, and declare any provisioned integration resources.",
    "language_review": "Test-only dependency leakage occurs when a production entry reaches a test-only target. Maven test scope and Gradle test source sets separate Java and Kotlin classpaths. Cargo separates dev-dependencies. Go excludes *_test.go from ordinary builds, but ordinary helper packages remain importable. JS, TS, Python and Ruby development installs can mask missing runtime packages. C depends on build targets and linking. All nine can access host state through helpers.",
    "rule_design": "Project analysis. Follow resolved calls from isolated tests to undeclared resources. Separately follow runtime import edges from production entries to test-only targets using the owning build manifest. Exclude erased TS type imports, test-owned fixtures and declared integration resources. Verify the production artifact with development dependencies omitted.",
    "examples": [],
    "cwes": [],
}
