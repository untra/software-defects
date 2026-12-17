use state_lens::{analysis::Engine, model::Effect};
use std::{fs, path::Path};

const RECIPE: &str = "retained-replay-position";
const LANGUAGES: [(&str, &str, &str); 5] = [
    ("go", "go", "clear(positions)"),
    ("rust", "rs", "positions.clear();"),
    ("javascript", "js", "positions.clear();"),
    ("typescript", "ts", "positions.clear();"),
    ("python", "py", "positions.clear()"),
];

#[test]
fn replay_matrix() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut engine = Engine::new().unwrap();
    for (language, ext, reset) in LANGUAGES {
        let uri = format!("file:///examples/main.{ext}");
        let mut check = |source: String, replay: bool, argument_write: bool| {
            engine
                .set(uri.clone(), language, source.clone(), None)
                .unwrap();
            let report = engine.analyze();
            let doc = report.documents.iter().find(|d| d.uri == uri).unwrap();
            assert!(!doc.parse_errors, "{language}: {source}");
            let findings: Vec<_> = doc
                .findings
                .iter()
                .filter(|f| f.mechanism.as_deref() == Some(RECIPE))
                .collect();
            assert_eq!(findings.len(), usize::from(replay), "{language}: {source}");
            for f in findings {
                assert!(source[f.trigger.start..f.trigger.end].contains('>'));
                let spans: Vec<_> = f
                    .evidence
                    .iter()
                    .map(|e| &source[e.range.start..e.range.end])
                    .collect();
                assert!(
                    spans.iter().any(|s| s.contains("++")
                        || s.contains("+= 1")
                        || s.contains(".set(")
                        || s.contains("] = ")),
                    "{language} counter write"
                );
                assert!(
                    spans
                        .iter()
                        .any(|s| s.contains("append(") || s.contains(".push(")),
                    "{language} admitted append"
                );
            }
            if source.contains("consumed") {
                assert!(!doc.findings.iter().any(
                    |f| f.origin == "direct" && matches!(f.effect, Effect::ArgumentMutation(_))
                ));
            }
            if argument_write {
                assert!(
                    doc.findings
                        .iter()
                        .any(|f| f.origin == "direct"
                            && matches!(f.effect, Effect::ArgumentMutation(_))),
                    "{language} missing argument write"
                );
            }
        };
        for (tree, original) in [("examples", true), ("examples-fixed", false)] {
            let base = root.join(tree).join(format!(
                "mutated-state/impure-functions/{language}/06_preview_position.{ext}"
            ));
            let base_source = fs::read_to_string(base).unwrap();
            check(base_source.clone(), false, original);
            if original && matches!(language, "javascript" | "typescript" | "rust") {
                let (declaration, alias) = if language == "rust" {
                    ("    let position =", "    let cursor = positions;")
                } else {
                    ("  const position =", "  const cursor = positions;")
                };
                let (signature, body) = base_source.split_once(declaration).unwrap();
                let (operations, rest) = body.split_once('}').unwrap();
                let aliased = format!(
                    "{signature}{alias}\n{declaration}{}}}{rest}",
                    operations.replace("positions.", "cursor.")
                );
                check(aliased, false, true);
            }
            let file = root.join(tree).join(format!(
                "compound-defects/data-corruption/{RECIPE}/{language}/01_parse_options.{ext}"
            ));
            let source = fs::read_to_string(file).unwrap();
            check(source.clone(), original, true);

            if original {
                if language == "go" {
                    check(
                        source.replace("positions[name]++", "positions[name] += 1"),
                        true,
                        true,
                    );
                }
                if matches!(language, "javascript" | "typescript") {
                    check(source.replace(';', ""), true, true);
                }
                check(
                    source
                        .replace("parse", "ingest")
                        .replace("positions", "cursors")
                        .replace("--tag", "--label"),
                    true,
                    false,
                );
                let unresolved = if language == "go" {
                    source.replace("r.apply(positions", "r.external(positions")
                } else {
                    source.replace("= advance(positions", "= external(positions")
                };
                check(unresolved, false, false);
                let call = source.rfind("--tag=a").unwrap();
                check(
                    format!(
                        "{}{}",
                        &source[..call],
                        source[call..].replace("--tag", "--other")
                    ),
                    false,
                    false,
                );
                let start = source
                    .lines()
                    .find(|line| line.trim_start().starts_with("for "))
                    .unwrap();
                let indent = &start[..start.len() - start.trim_start().len()];
                check(
                    source.replacen(start, &format!("{indent}{reset}\n{start}"), 1),
                    false,
                    false,
                );
                check(source.replace("--tag=b", "--kind=a"), true, false);
                check(source.replace("--tag=b", "--tag=a"), true, false);
            }
        }
        engine.remove(&uri);
    }
}
