LESSON = {
    "slug": "hermetic-failure",
    "name": "Hermetic Failure",
    "tagline": "when a test or import crosses its declared boundary",
    "description": "A hermetic failure occurs when a test reads or changes state outside its declared environment, or when test-only code, debug behavior, or test data crosses into a release. In the first case, an imported helper can silently read host preferences, consult the wall clock, contact a service, or reuse a file from a previous run, so the result depends on where or when the test runs. In the second, a release can expose functionality or information intended only for development and testing.",
    "essence": "Give each test ownership of its directory, clock, environment, and transport. Keep test helpers, debug switches, and fixtures out of the release.",
    "language_review": "Test-only dependency leakage occurs when a production entry reaches a test-only target. Maven test scope and Gradle test source sets separate Java and Kotlin classpaths. Cargo separates dev-dependencies. Go excludes *_test.go from ordinary builds, but ordinary helper packages remain importable. JS, TS, Python and Ruby development installs can mask missing runtime packages. C depends on build targets and linking. All nine can access host state through helpers.",
    "rule_design": "Project analysis. Follow resolved calls from isolated tests to undeclared resources. Separately follow runtime import edges from production entries to test-only targets using the owning build manifest. Exclude erased TS type imports, test-owned fixtures and declared integration resources. Verify the production artifact with development dependencies omitted. Classify each finding separately. A test that depends on the clock or host is a test-isolation failure with no CWE. A production import of a test helper warrants inspection. Assign CWE-489 when the release actually enables debug behavior, CWE-531 when accessible test code contains sensitive information, and both when both conditions hold. Use fictional values in examples.",
    "examples": [],
    "cwes": [
        {"id": "CWE-489", "name": "Active Debug Code", "url": "https://cwe.mitre.org/data/definitions/489.html",
         "applies_when": "Debug behavior remains enabled in the released product, for example a test helper registers a diagnostic command that the production build still accepts."},
        {"id": "CWE-531", "name": "Inclusion of Sensitive Information in Test Code", "url": "https://cwe.mitre.org/data/definitions/531.html",
         "applies_when": "Test code shipped with or reachable from the release contains sensitive information, for example a distributed helper whose sample configuration holds a credential."},
    ],
}
