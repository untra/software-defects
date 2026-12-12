use state_lens::{
    analysis::Engine,
    model::{Finding, FindingAssessment},
};

fn leak_findings(lang: &str, source: &str) -> Vec<Finding> {
    let mut engine = Engine::new().unwrap();
    engine
        .set("file:///fixture".into(), lang, source.into(), Some(1))
        .unwrap();
    engine
        .analyze()
        .documents
        .into_iter()
        .flat_map(|d| d.findings)
        .filter(|f| f.defect == "resource-leaks" && f.assessment != FindingAssessment::Usage)
        .collect()
}

fn all_resource_findings(lang: &str, source: &str) -> Vec<Finding> {
    let mut engine = Engine::new().unwrap();
    engine
        .set("file:///fixture".into(), lang, source.into(), Some(1))
        .unwrap();
    engine
        .analyze()
        .documents
        .into_iter()
        .flat_map(|d| d.findings)
        .filter(|f| f.defect == "resource-leaks")
        .collect()
}

#[test]
fn javascript_listener_identity_and_finally_timing() {
    let failing = include_str!(
        "../../../examples/shared-state/resource-leaks/javascript/01_listener_never_removed.js"
    );
    let hits = leak_findings("javascript", failing);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].mechanism.as_deref(), Some("unremoved-listener"));
    assert!(hits[0].explanation.contains("configBus"));
    assert!(hits[0].evidence.len() >= 2);

    let fixed = include_str!(
        "../../../examples-fixed/shared-state/resource-leaks/javascript/01_listener_never_removed.js"
    );
    assert!(leak_findings("javascript", fixed).is_empty());

    // Changing only the callback passed to .off() to a fresh textually identical arrow restores the warning.
    let wrong_callback = fixed.replace(
        r#"configBus.off("reload", onReload);"#,
        r#"configBus.off("reload", () => console.log(`request ${id} saw reload`));"#,
    );
    assert_ne!(wrong_callback, fixed);
    let restored = leak_findings("javascript", &wrong_callback);
    assert_eq!(restored.len(), 1);
    assert_eq!(restored[0].mechanism.as_deref(), Some("unremoved-listener"));
}

#[test]
fn typescript_listener_interval_and_error_path_file_handle() {
    let ts_listener = include_str!(
        "../../../examples/shared-state/resource-leaks/typescript/01_listener_never_removed.ts"
    );
    let hits = leak_findings("typescript", ts_listener);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].mechanism.as_deref(), Some("unremoved-listener"));
    let ts_listener_fixed = include_str!(
        "../../../examples-fixed/shared-state/resource-leaks/typescript/01_listener_never_removed.ts"
    );
    assert!(leak_findings("typescript", ts_listener_fixed).is_empty());

    let ts_interval = include_str!(
        "../../../examples/shared-state/resource-leaks/typescript/02_interval_never_cleared.ts"
    );
    let hits = leak_findings("typescript", ts_interval);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].mechanism.as_deref(), Some("uncleared-timer"));
    let ts_interval_fixed = include_str!(
        "../../../examples-fixed/shared-state/resource-leaks/typescript/02_interval_never_cleared.ts"
    );
    assert!(leak_findings("typescript", ts_interval_fixed).is_empty());

    let ts_file = include_str!(
        "../../../examples/shared-state/resource-leaks/typescript/03_file_handle_not_closed_on_error.ts"
    );
    let hits = leak_findings("typescript", ts_file);
    assert_eq!(hits.len(), 1);
    assert_eq!(
        hits[0].mechanism.as_deref(),
        Some("unclosed-handle-on-error")
    );
    let ts_file_fixed = include_str!(
        "../../../examples-fixed/shared-state/resource-leaks/typescript/03_file_handle_not_closed_on_error.ts"
    );
    assert!(leak_findings("typescript", ts_file_fixed).is_empty());

    // Moving close() from finally to the success path exposes the exceptional exit.
    let moved_close = ts_file_fixed.replace(
        "  try { return JSON.parse(await file.readFile(\"utf8\")); }\n  finally { await file.close(); }",
        "  const parsed = JSON.parse(await file.readFile(\"utf8\"));\n  await file.close();\n  return parsed;",
    );
    assert_ne!(moved_close, ts_file_fixed);
    let exposed = leak_findings("typescript", &moved_close);
    assert_eq!(exposed.len(), 1);
    assert_eq!(
        exposed[0].mechanism.as_deref(),
        Some("unclosed-handle-on-error")
    );
}

#[test]
fn go_defer_in_loop_and_per_iteration_helper_and_error_paths() {
    let loop_defer =
        include_str!("../../../examples/shared-state/resource-leaks/go/01_defer_close_in_loop.go");
    let hits = leak_findings("go", loop_defer);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].mechanism.as_deref(), Some("deferred-close-in-loop"));
    assert!(hits[0].explanation.contains("countLines"));
    assert!(hits[0].evidence.len() >= 3);

    let loop_fixed = include_str!(
        "../../../examples-fixed/shared-state/resource-leaks/go/01_defer_close_in_loop.go"
    );
    assert!(leak_findings("go", loop_fixed).is_empty());

    // Moving the Go defer into a per-iteration helper clears the warning.
    let per_iter_helper = r#"package main

import "os"

func processOne(p string) error {
	f, err := os.Open(p)
	if err != nil {
		return err
	}
	defer f.Close()
	return nil
}

func countLines(paths []string) (int, error) {
	total := 0
	for _, p := range paths {
		if err := processOne(p); err != nil {
			return total, err
		}
		total++
	}
	return total, nil
}
"#;
    assert!(leak_findings("go", per_iter_helper).is_empty());

    // Early error return skipping close
    let err_path = include_str!(
        "../../../examples/shared-state/resource-leaks/go/02_close_skipped_on_error_path.go"
    );
    let hits = leak_findings("go", err_path);
    assert_eq!(hits.len(), 1);
    assert_eq!(
        hits[0].mechanism.as_deref(),
        Some("unclosed-handle-on-error")
    );
    let err_fixed = include_str!(
        "../../../examples-fixed/shared-state/resource-leaks/go/02_close_skipped_on_error_path.go"
    );
    assert!(leak_findings("go", err_fixed).is_empty());

    // Unclosed HTTP response body
    let http_leak = include_str!(
        "../../../examples/shared-state/resource-leaks/go/04_response_body_not_closed.go"
    );
    let hits = leak_findings("go", http_leak);
    assert_eq!(hits.len(), 1);
    assert_eq!(
        hits[0].mechanism.as_deref(),
        Some("unclosed-handle-on-error")
    );
    let http_fixed = include_str!(
        "../../../examples-fixed/shared-state/resource-leaks/go/04_response_body_not_closed.go"
    );
    assert!(leak_findings("go", http_fixed).is_empty());
}

#[test]
fn python_exception_path_callback_registry_and_timer_negative_control() {
    let file_err = include_str!(
        "../../../examples/shared-state/resource-leaks/python/01_file_open_on_error.py"
    );
    let hits = leak_findings("python", file_err);
    assert_eq!(hits.len(), 1);
    assert_eq!(
        hits[0].mechanism.as_deref(),
        Some("unclosed-handle-on-error")
    );
    // Evidence should include the explicit `raise OSError("disk full")` inside Handle.write
    assert!(hits[0]
        .evidence
        .iter()
        .any(|e| file_err[e.range.start..e.range.end].contains("raise OSError")));

    // Wrapping in finally clears the warning
    let with_finally = file_err.replace("        handle.close()\n", "").replace(
        "        pass\n",
        "        pass\n    finally:\n        handle.close()\n",
    );
    assert!(leak_findings("python", &with_finally).is_empty());

    // Callback retained by module-level registry via resolved helper subscribe(fn)
    let callback = include_str!(
        "../../../examples/shared-state/resource-leaks/python/02_callback_never_removed.py"
    );
    let hits = leak_findings("python", callback);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].mechanism.as_deref(), Some("unremoved-listener"));
    assert!(hits[0]
        .evidence
        .iter()
        .any(|e| callback[e.range.start..e.range.end].contains("listeners.append")));

    // Negative control: one-shot Timer started and joined completes before owner exits.
    let timer = include_str!(
        "../../../examples/shared-state/resource-leaks/python/03_timer_never_cancelled.py"
    );
    assert!(leak_findings("python", timer).is_empty());
}

#[test]
fn rust_rc_cycle_weak_edge_and_mem_forget() {
    let rc_cycle = include_str!(
        "../../../examples/shared-state/resource-leaks/rust/01_rc_cycle_never_dropped.rs"
    );
    let hits = leak_findings("rust", rc_cycle);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].mechanism.as_deref(), Some("rc-reference-cycle"));

    let rc_fixed = include_str!(
        "../../../examples-fixed/shared-state/resource-leaks/rust/01_rc_cycle_never_dropped.rs"
    );
    assert!(leak_findings("rust", rc_fixed).is_empty());

    // Replacing just ONE strong edge with Weak breaks the cycle.
    let one_weak = rc_cycle.replace("Rc::clone(&client)", "Rc::downgrade(&client)");
    assert_ne!(one_weak, rc_cycle);
    assert!(leak_findings("rust", &one_weak).is_empty());

    let forget = include_str!(
        "../../../examples/shared-state/resource-leaks/rust/02_mem_forget_skips_release.rs"
    );
    let hits = leak_findings("rust", forget);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].mechanism.as_deref(), Some("forgotten-drop-guard"));
    assert!(hits[0]
        .evidence
        .iter()
        .any(|e| forget[e.range.start..e.range.end].contains("impl Drop for Connection")));

    let forget_fixed = include_str!(
        "../../../examples-fixed/shared-state/resource-leaks/rust/02_mem_forget_skips_release.rs"
    );
    assert!(leak_findings("rust", forget_fixed).is_empty());
}

#[test]
fn preserves_existing_lifecycle_annotations() {
    let go_fixed = include_str!(
        "../../../examples-fixed/shared-state/resource-leaks/go/02_close_skipped_on_error_path.go"
    );
    let all = all_resource_findings("go", go_fixed);
    assert!(all.iter().any(|f| f.resolution == "resource-lifecycle"));
    assert!(all.iter().any(|f| f.resolution == "resource-binding"));
    assert!(all.iter().all(|f| f.assessment == FindingAssessment::Usage));
}
