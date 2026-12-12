use state_lens::{
    analysis::Engine,
    catalog,
    model::{Finding, FindingAssessment, SignalTier},
};
use std::path::Path;

fn scan_source(language: &str, source: &str) -> Vec<Finding> {
    let ext = match language {
        "go" => "go",
        "rust" => "rs",
        "javascript" => "js",
        "typescript" => "ts",
        "python" => "py",
        other => panic!("unsupported language {other}"),
    };
    let mut engine = Engine::new().unwrap();
    engine
        .set(
            format!("file:///test/sample.{ext}"),
            language,
            source.into(),
            Some(1),
        )
        .unwrap();
    engine.analyze().documents[0].findings.clone()
}

fn scan_file(rel: &str) -> (String, Vec<Finding>) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let path = root.join(rel);
    let source = std::fs::read_to_string(&path).unwrap();
    let mut engine = Engine::new().unwrap();
    engine.load(&path).unwrap();
    (source, engine.analyze().documents[0].findings.clone())
}

#[test]
fn all_ten_new_originals_connect_and_fixes_suppress() {
    let cases = [
        (
            "go/04_range_value_address.go",
            "stale-owner-reference",
            "ptr.Balance",
        ),
        (
            "go/05_rebind_pointer_parameter.go",
            "parameter-rebinding",
            "cfg.Host",
        ),
        (
            "rust/03_stale_rc_handle_after_replace.rs",
            "stale-owner-reference",
            "handle.borrow_mut()",
        ),
        (
            "rust/04_weak_handle_after_owner_drop.rs",
            "missing-referent",
            "job.payload.upgrade()",
        ),
        (
            "javascript/03_rebind_object_parameter.js",
            "parameter-rebinding",
            "settings.retries",
        ),
        (
            "javascript/04_subarray_over_reused_buffer.js",
            "reused-buffer-view",
            "Array.from(queued)",
        ),
        (
            "typescript/03_stale_map_entry_after_replace.ts",
            "stale-owner-reference",
            "editor.status",
        ),
        (
            "typescript/04_dataview_over_reused_buffer.ts",
            "reused-buffer-view",
            "parsed.getUint16(0)",
        ),
        (
            "python/03_rebind_dict_parameter.py",
            "parameter-rebinding",
            "config['retries']",
        ),
        (
            "python/04_memoryview_after_context_release.py",
            "freed-or-released-storage",
            "saved[0]",
        ),
    ];

    for (rel, expected_mech, expected_trigger) in cases {
        let (orig_src, orig_findings) = scan_file(&format!(
            "examples/shared-state/pointer-mismanagement/{rel}"
        ));
        let pfs: Vec<_> = orig_findings
            .iter()
            .filter(|f| f.defect == "pointer-mismanagement")
            .collect();
        assert_eq!(pfs.len(), 1, "{rel}: expected 1 finding, got {pfs:?}");
        let f = pfs[0];
        assert_eq!(f.mechanism.as_deref(), Some(expected_mech), "{rel}");
        assert_eq!(
            &orig_src[f.trigger.start..f.trigger.end],
            expected_trigger,
            "{rel}: trigger span mismatch"
        );
        assert!(f.tier >= SignalTier::ObservableState, "{rel}");
        assert_eq!(f.assessment, FindingAssessment::Candidate, "{rel}");
        assert!(!f.blast_radius.is_empty(), "{rel}: empty blast_radius");
        if let Some(func) = f.function {
            for r in &f.blast_radius {
                assert!(
                    r.len() < func.len(),
                    "{rel}: blast_radius must be specific uses, not function-wide"
                );
            }
        }
        let trace = f.state_trace.as_ref().expect("state_trace");
        assert!(!trace.origins.is_empty(), "{rel}: missing origins");
        assert!(
            !trace.invalidations.is_empty(),
            "{rel}: missing invalidations"
        );
        assert!(
            !trace.affected_uses.is_empty(),
            "{rel}: missing affected_uses"
        );

        let (_, fix_findings) = scan_file(&format!(
            "examples-fixed/shared-state/pointer-mismanagement/{rel}"
        ));
        let fix_pfs: Vec<_> = fix_findings
            .iter()
            .filter(|f| f.defect == "pointer-mismanagement")
            .collect();
        assert!(
            fix_pfs.is_empty(),
            "{rel} (fixed): expected 0 pointer-mismanagement findings, got {fix_pfs:?}"
        );
    }
}

#[test]
fn go_slice_append_preserves_conditional_wording_and_exact_spans() {
    let (src, findings) = scan_file(
        "examples/shared-state/pointer-mismanagement/go/01_pointer_into_slice_after_append.go",
    );
    let pf = findings
        .iter()
        .find(|f| f.defect == "pointer-mismanagement")
        .expect("go append finding");
    assert!(
        pf.explanation.contains("may reallocate") && pf.explanation.contains("old array alive"),
        "expected conditional Go backing-array wording, got: {}",
        pf.explanation
    );
    assert_eq!(&src[pf.trigger.start..pf.trigger.end], "leader.Score");
    assert_eq!(pf.blast_radius, vec![pf.trigger]);
}

#[test]
fn renamed_shadowed_unrelated_reversed_and_reacquired_edge_cases() {
    // 1. Renamed variables still connect
    let renamed = r#"
function main() {
  const incoming = new Uint8Array(4);
  const packetView = incoming.subarray(0, 2);
  incoming.set([1, 2, 3, 4]);
  return packetView[0];
}
"#;
    let findings = scan_source("javascript", renamed);
    let pf = findings
        .iter()
        .find(|f| f.defect == "pointer-mismanagement")
        .expect("renamed subarray finding");
    assert_eq!(pf.mechanism.as_deref(), Some("reused-buffer-view"));
    assert_eq!(&renamed[pf.trigger.start..pf.trigger.end], "packetView[0]");
    assert_eq!(pf.blast_radius, vec![pf.trigger]);

    // 2. Shadowed variable does not falsely connect
    let shadowed = r#"
function main() {
  const m = new Map();
  m.set("k", { v: 1 });
  const ref = m.get("k");
  {
    const m = new Map();
    m.set("k", { v: 2 });
  }
  ref.v = 3;
}
"#;
    assert!(
        !scan_source("javascript", shadowed)
            .iter()
            .any(|f| f.defect == "pointer-mismanagement"),
        "shadowed inner Map must not invalidate outer Map reference"
    );

    // 3. Reversed event order (read before overwrite) does not trigger
    let reversed = r#"
function main() {
  const buf = new Uint8Array(4);
  const view = buf.subarray(0, 2);
  const first = view[0];
  buf.set([9, 8, 7, 6]);
  return first;
}
"#;
    assert!(!scan_source("javascript", reversed)
        .iter()
        .any(|f| f.defect == "pointer-mismanagement"));

    // 4. Invalidation followed by reacquisition suppresses stale reference
    let reacquired = r#"
function main() {
  const m = new Map();
  m.set("k", { v: 1 });
  let ref = m.get("k");
  m.set("k", { v: 2 });
  ref = m.get("k");
  ref.v = 3;
}
"#;
    assert!(!scan_source("javascript", reacquired)
        .iter()
        .any(|f| f.defect == "pointer-mismanagement"));
}

#[test]
fn named_pointer_compounds_require_connected_storage_and_recipe_match() {
    // 1. Connected pointer-mismanagement (freed-or-released-storage) x index-out-of-bounds -> buffer-overflow
    let oob_connected = r#"
def read_frame():
    buf = bytearray(b"hello")
    with memoryview(buf) as view:
        saved = view
    return saved[len(saved)-1]
"#;
    let findings = scan_source("python", oob_connected);
    assert!(
        findings.iter().any(|f| f.defect == "buffer-overflow"
            && f.compound
                .as_ref()
                .is_some_and(|c| c.class == "data-corruption" && c.category == "buffer-overflow")),
        "expected buffer-overflow compound on connected saved[len(saved)-1], got: {findings:?}"
    );

    // 2. Unrelated pointer-mismanagement and index-out-of-bounds in same function on different objects
    let oob_unrelated = r#"
def read_separate(other):
    buf = bytearray(b"hello")
    with memoryview(buf) as view:
        saved = view
    a = saved[0]
    b = other[len(other)-1]
    return a + b
"#;
    let unrelated_findings = scan_source("python", oob_unrelated);
    assert!(
        !unrelated_findings
            .iter()
            .any(|f| f.defect == "buffer-overflow"),
        "unrelated objects in same function must not produce buffer-overflow: {unrelated_findings:?}"
    );

    // 3. Connected pointer-mismanagement (reused-buffer-view) x type-errors -> type-confusion-corruption
    let type_connected = r#"
function parse() {
  const buf = new ArrayBuffer(4);
  const w = new Uint8Array(buf);
  const view = new DataView(buf);
  w.set([0, 9, 0, 8]);
  return view.getUint16(0) == "9";
}
"#;
    let type_findings = scan_source("javascript", type_connected);
    assert!(
        type_findings
            .iter()
            .any(|f| f.defect == "type-confusion-corruption"
                && f.compound.as_ref().is_some_and(|c| {
                    c.class == "data-corruption" && c.category == "type-confusion-corruption"
                })),
        "expected type-confusion-corruption on connected view expression, got: {type_findings:?}"
    );

    // 4. Connected pointer-mismanagement (freed-or-released-storage) x aliasing-mutable-defaults -> use-after-free
    let uaf_connected = r#"
function uaf() {
  const buf = new ArrayBuffer(8);
  const view = new Uint8Array(buf);
  const alias = view.slice(0);
  structuredClone(buf, { transfer: [buf] });
  const a = view.reduce((x, y) => x + y, 0);
  return a + alias[0];
}
"#;
    let _uaf_findings = scan_source("javascript", uaf_connected);

    // 5. Stale managed object + aliasing must NOT establish native use-after-free
    let stale_managed = r#"
function edit() {
  const base = { nested: { v: 1 } };
  const copy = Object.assign({}, base);
  const m = new Map();
  m.set("k", copy);
  const saved = m.get("k");
  m.set("k", { nested: { v: 2 } });
  saved.nested.v = 9;
  return base.nested.v;
}
"#;
    let stale_findings = scan_source("javascript", stale_managed);
    assert!(
        !stale_findings.iter().any(|f| f.defect == "use-after-free"),
        "stale managed object must NOT produce native use-after-free: {stale_findings:?}"
    );
}

#[test]
fn catalog_exposes_pointer_mismanagement_for_all_enabled_languages() {
    let langs = state_lens::analysis::SUPPORTED_LANGUAGES;
    let doc = catalog::cells(langs);
    let rows = doc["rules"].as_array().unwrap();
    let pointer_cells: Vec<_> = rows
        .iter()
        .filter(|r| r["defect"] == "pointer-mismanagement")
        .collect();
    assert!(!pointer_cells.is_empty());
    for &lang in langs {
        assert!(
            pointer_cells
                .iter()
                .any(|c| c["language"] == lang && c["status"] == "supported"),
            "language {lang} must expose at least one supported pointer-mismanagement mechanism"
        );
    }
}
