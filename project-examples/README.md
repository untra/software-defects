# Project examples

Each family/defect/case directory belongs to the matching lesson. Copy a single variant to a fresh workspace before running or analyzing it. Preserve its paths and use that workspace as the resolution root. Build products belong in the temporary copy. The original and fixed roots include all local imports and build configuration.

## Authoring

Copy an existing case and edit its external manifest. Version 1 uses a permanent lowercase, hyphen-separated case ID, language slug, title, invariant and proposed rule ID. In each variant, list every UTF-8 file exactly once in reading order, using root-relative POSIX paths. Set the entry point, expected finding count and exact stdout (omit the final newline). Trees may differ. Keep labels, rationale and scoring data outside both roots.

Each evidence record specifies its variant, path, inclusive one-based start and end lines, and role. One original primary location anchors the finding. Imports, calls and declarations support it. Repair locations explain the fix. To link to a file, copy its permalink in the lesson.

## Proposed rules

| Rule ID | Required evidence | Primary location | Repair condition |
| --- | --- | --- | --- |
| shared-owner | Two independent requests or batches reach the same module-owned mutable state. The second observes the first one's write. | JS helper return exposing the shared list, or Go package-level counter declaration | Each request or batch owns fresh state. |
| nested-alias | Calls to an imported factory produce distinct outer objects with the same mutable member. A write through one is visible through the other. | Shallow copy in the factory | Each call also allocates the nested array. |
| early-snapshot | Module initialization captures a value, its owner later updates it, and an imported reader returns the capture. | Binding that captures the value | Reader looks up the live setting. |
| stale-derived | A cached read precedes a write to its input, then another lookup reuses the old result. | Setter write leaving the cached value valid | Setter invalidates the derived value. |

A harness runs each variant separately and normalizes finding paths relative to its root. `cargo test --test project_examples` in tooling/state-lens scores the cases whose rule State Lens implements (currently non-hermetic-test and test-only-runtime-import). Match the rule ID and primary path and require overlapping line ranges. Check the exact count for the target rule, including zero for the repair. Supporting evidence describes the explanation and never adds to the count. Source filenames, imports and project configuration remain available to the scanner. Only the harness reads this manifest.

## Checks

Run `python3 tooling/test_project_runs.py` with Node, TypeScript's tsc, Go, Cargo and Python on PATH. From src, run `python3 -m unittest test_project_corpus test_build` to check validation and site rendering. Legacy inventory, coverage and blind exports continue to use examples and examples-fixed.

## Common-defect rule designs

These cases use the v1 scoring contract above. Trace each variant independently. Parse the source and build metadata to infer the program's boundaries. The external expectations are available only to the evaluator.

| Rule | Entry, evidence and primary finding | Negative control |
| --- | --- | --- |
| non-hermetic-test | Start at an isolated test. Follow calls to a resource operation and trace its input to the ambient environment. Anchor the finding at the host path lookup, wall-clock read or default outbound transport. The call in the test supports the finding. | An owned temporary directory, supplied instant, injected transport or explicitly provisioned integration resource. The transport demonstration intercepts the attempted call to keep the example offline. |
| test-only-runtime-import | Start at the production package entry. Follow runtime imports, including intermediary adapters. Anchor the first edge into a test-only target. Support it with the owning manifest or source-set declaration. | Imports from test entries, erased TS type imports and production dependencies. Resolve dynamic or conditional imports only when their actual targets are known. |
| validator-drift | Compare structurally similar validators of the same business field. Show the differing predicates and a boundary input accepted by only one caller. Anchor the inconsistent predicate. | Both consumers use the same validation function. Similar predicates for unrelated domains require review. |
| swallowed-load-error | Trace a read error to a fallback collection, then to a caller that interprets it as a successful empty load. Anchor the fallback. | A valid empty file still produces an empty collection. A missing file reaches the caller's error handler. |

### Tree-sitter capture and resolution plan

Use each pinned grammar to capture the syntax below. Resolve names before classifying an API, accounting for shadowing and aliases. Reuse the State Lens call graph where supported. Unsupported imports, generated code, dynamic dispatch and unevaluated build conditions leave an incomplete path. A scanner must also know the test's allowed resources.

| Adapter | Candidate syntax | Required project facts |
| --- | --- | --- |
| JavaScript | Import/export sources and literal require calls, call expressions for fetch, Date.now and filesystem access | Resolve package entries, relative modules, local re-exports and the nearest package.json. Distinguish dev-only packages from runtime dependencies. |
| TypeScript | JS runtime edges plus type-only import/export modifiers, including mixed import lists | Account for emitted imports, tsconfig resolution and package scopes. Exclude erased declarations and record unresolved aliases. |
| Python | import/from bindings and calls to Path.home, environment lookups, date/time reads and HTTP clients | Resolve module paths and imported helpers. Trace the directory or transport back to the fixture. Resolve test dependency groups against the production environment. |
| Rust | use declarations, scoped calls, attributes and module declarations | Resolve crate modules, cfg(test) and Cargo dependency kinds for the selected target. Trace std::time and filesystem calls through helpers. Macro expansion requires compiler evidence. |
| Go | Import specs, selector and call expressions | Resolve package aliases and the selected module and build target. Distinguish ordinary helpers from files ending in _test.go. Distinguish time.Now from a supplied time.Time. |

For the JVM comparison, a main-source import of a class supplied solely by a Maven test-scoped dependency fails during main compilation. A Gradle Java project using testImplementation provides a similar source-set boundary. Misplacing the helper in main sources defeats this defense. These classpath rules do not constrain the resources a running test can access. [Maven dependency scopes](https://maven.apache.org/guides/introduction/introduction-to-dependency-mechanism.html) · [Gradle source sets](https://docs.gradle.org/current/userguide/java_plugin.html)

The execution harness seeds a private home for host-preferences, a leftover DEPLOY_REGION for region-environment and a prior ledger file in TMPDIR for scratch-ledger. It probes production-adapter with both development and production-only offline npm installs, and preloads an outbound-call interceptor for transport-default. Use the harness for these cases so the original variants encounter controlled host state. A Go entry ending in _test.go runs as a compiled test binary, whose stdout ends with PASS. A Rust entry under tests/ runs with cargo test --test. Declare that target with harness = false so stdout contains only the program's output.

### Candidate captures for the existing common lessons

Use the following constructs as query starting points in the five supported grammars. The website describes the semantic check for each row. Query Lab can test the syntax captures per file. Cross-file comparisons and semantic conclusions require a separate analysis pass.

| Lesson | JS and TS | Python | Go | Rust | Evidence after capture |
| --- | --- | --- | --- | --- | --- |
| Copy-pasta | Function and arrow bodies | Function suites | Function and method blocks | Function bodies | Compare substantial normalized subtrees, retain differing literals and tie the pair to one invariant. |
| Rule of three | Exported functions and methods | Functions and methods | Functions and methods | Functions and impl methods | Group at least three distinct definitions. Exclude generated code. Review whether the same domain knowledge is repeated. |
| Magic numbers | Literals in binary expressions and call arguments | Literals in comparisons and calls | Basic literals in expressions | Literal expressions in comparisons and arguments | Exclude declarations, conventional indexing and named enum discriminants. Infer a domain role before suggesting a constant. |
| Off-by-one | Inclusive comparison to array.length plus subscript | range with len plus one and subscript | Inclusive bound with len and index expression | Inclusive range ending at len() and index expression | Match the collection and loop-variable bindings and account for intervening guards. |
| Naming | Binding patterns and declarations, TS type names | Function, class and parameter names | Package, function and type declarations | Item names and binding patterns | Apply the convention for that declaration's role. Preserve externally defined names. |
| Error handling | Empty catch or rejection callback | Except suite returning an empty collection or passing | Blank assignment in error result position | Discarded Result or a default supplied on error | Resolve result types and follow the consumer. Document explicitly handled fallback cases. |
| Dependency issues | Import specifier plus package.json and lock | Import plus distribution metadata and lock, accounting for distribution/module name differences | Import path plus go.mod and selected module graph | use paths plus Cargo manifest and resolved graph | Determine the artifact and resolved version. Advisories are external evidence. |
| Injection and taint | Template substitutions or concatenation in modeled sink arguments | Formatted strings in database or process calls | Formatted strings passed to query or process APIs | Formatted values passed to modeled query or process APIs | Resolve source, sink, arguments and library-specific parameter binding. Formatting alone is insufficient. |
| Runtime and integration | Handler registration and debug settings | Framework settings and handler decorators | HTTP handler registration and middleware wrapping | Router construction and middleware configuration | Confirm the deployed setting or response in a controlled integration test. |
