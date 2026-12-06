use serde_json::Value;
use state_lens::{analysis::Engine, model::position};
use std::path::{Path, PathBuf};

const SCORED_RULES: &[&str] = &[
    "non-hermetic-test",
    "test-only-runtime-import",
    "caller-observes-mutation",
    "stale-bounds-check",
    "writable-security-state",
];
const PRIMARY: &str = "primary";
const ORIGINAL: &str = "original";

fn corpus() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../project-examples")
}

fn manifests() -> Vec<PathBuf> {
    let mut found = vec![];
    for family in std::fs::read_dir(corpus()).unwrap().flatten() {
        for defect in std::fs::read_dir(family.path())
            .into_iter()
            .flatten()
            .flatten()
        {
            for case in std::fs::read_dir(defect.path())
                .into_iter()
                .flatten()
                .flatten()
            {
                let manifest = case.path().join("manifest.json");
                if manifest.is_file() {
                    found.push(manifest);
                }
            }
        }
    }
    found.sort();
    found
}

fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap().flatten() {
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).unwrap();
        }
    }
}

fn workspace(case: &str, variant: &str, source: &Path) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("project-examples")
        .join(case)
        .join(variant);
    let _ = std::fs::remove_dir_all(&root);
    copy(source, &root);
    root.canonicalize().unwrap()
}

struct Located {
    path: String,
    first_line: usize,
    last_line: usize,
}

fn findings(root: &Path, rule: &str) -> Vec<Located> {
    let mut engine = Engine::new().unwrap();
    engine.load(root).unwrap();
    assert!(
        engine.skipped.is_empty(),
        "{}: {:?}",
        root.display(),
        engine.skipped
    );
    let mut located = vec![];
    for document in engine.analyze().documents {
        let path = url::Url::parse(&document.uri)
            .unwrap()
            .to_file_path()
            .unwrap();
        let source = std::fs::read_to_string(&path).unwrap();
        for finding in document
            .findings
            .iter()
            .filter(|f| f.mechanism.as_deref() == Some(rule))
        {
            let end = finding
                .trigger
                .end
                .saturating_sub(1)
                .max(finding.trigger.start);
            located.push(Located {
                path: path
                    .strip_prefix(root)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/"),
                first_line: position(&source, finding.trigger.start).line + 1,
                last_line: position(&source, end).line + 1,
            });
        }
    }
    located
}

#[test]
fn project_examples_match_their_manifests() {
    let mut scored = 0;
    for manifest_path in manifests() {
        let manifest: Value =
            serde_json::from_str(&std::fs::read_to_string(&manifest_path).unwrap()).unwrap();
        let rule = manifest["rule"].as_str().unwrap();
        if !SCORED_RULES.contains(&rule) {
            continue;
        }
        let id = manifest["id"].as_str().unwrap();
        let case = manifest_path.parent().unwrap();
        for (variant, spec) in manifest["variants"].as_object().unwrap() {
            let root = workspace(id, variant, &case.join(variant));
            let actual = findings(&root, rule);
            let expected = spec["expected_findings"].as_u64().unwrap() as usize;
            let described: Vec<_> = actual
                .iter()
                .map(|l| format!("{}:{}-{}", l.path, l.first_line, l.last_line))
                .collect();
            assert_eq!(
                actual.len(),
                expected,
                "{id}/{variant}: {rule} findings {described:?}"
            );
            if variant == ORIGINAL {
                let primary = manifest["evidence"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|e| e["role"] == PRIMARY && e["variant"] == ORIGINAL)
                    .unwrap();
                let (path, start, end) = (
                    primary["path"].as_str().unwrap(),
                    primary["start"].as_u64().unwrap() as usize,
                    primary["end"].as_u64().unwrap() as usize,
                );
                assert!(
                    actual
                        .iter()
                        .any(|l| l.path == path && l.first_line <= end && start <= l.last_line),
                    "{id}: no {rule} finding overlaps {path}:{start}-{end}; got {described:?}"
                );
            }
            scored += 1;
        }
    }
    assert!(scored > 0, "no project examples use a scored rule");
}
