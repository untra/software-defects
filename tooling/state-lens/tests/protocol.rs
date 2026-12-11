use serde_json::{json, Value};
use state_lens::{model::position, server::read_message};
use std::{
    io::{BufReader, Write},
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
    thread,
    time::Duration,
};
const PUBLISH: &str = "textDocument/publishDiagnostics";
const CLOCK_URI: &str = "file:///state-lens-tests/clock.ts";
const CLOCK_SOURCE: &str = "function clock() { return Date.now(); }\n";
struct Server {
    child: Child,
    input: ChildStdin,
    output: BufReader<ChildStdout>,
    next: u64,
    notifications: Vec<Value>,
}
impl Server {
    fn start() -> Self {
        Self::start_with(Value::Null)
    }
    fn start_with(options: Value) -> Self {
        Self::start_with_capabilities(options, json!({}))
    }
    fn start_with_capabilities(options: Value, capabilities: Value) -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_state-lens"))
            .arg("serve")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let input = child.stdin.take().unwrap();
        let output = BufReader::new(child.stdout.take().unwrap());
        let mut server = Self {
            child,
            input,
            output,
            next: 0,
            notifications: vec![],
        };
        let result = server.request(
            "initialize",
            json!({"capabilities":capabilities,"initializationOptions":options}),
        );
        assert_eq!(
            result["result"]["capabilities"]["positionEncoding"],
            "utf-16"
        );
        assert_eq!(
            result["result"]["capabilities"]["experimental"]["stateLens"]["stateAnnotations"],
            2
        );
        assert_eq!(
            result["result"]["capabilities"]["experimental"]["stateLens"]["sharedState"],
            1
        );
        server.notify("initialized", json!({}));
        server
    }
    fn send(&mut self, message: Value) {
        let bytes = serde_json::to_vec(&message).unwrap();
        write!(self.input, "Content-Length: {}\r\n\r\n", bytes.len()).unwrap();
        self.input.write_all(&bytes).unwrap();
        self.input.flush().unwrap();
    }
    fn notify(&mut self, method: &str, params: Value) {
        self.send(json!({"jsonrpc":"2.0","method":method,"params":params}));
    }
    fn request(&mut self, method: &str, params: Value) -> Value {
        self.next += 1;
        let id = self.next;
        self.send(json!({"jsonrpc":"2.0","id":id,"method":method,"params":params}));
        loop {
            let response = read_message(&mut self.output).unwrap().unwrap();
            if response["id"] == id {
                return response;
            }
            if response.get("id").is_none() {
                self.notifications.push(response);
            }
        }
    }
    fn published(&mut self, uri: &str) -> Value {
        loop {
            if let Some(index) = self
                .notifications
                .iter()
                .position(|n| n["method"] == PUBLISH && n["params"]["uri"] == uri)
            {
                return self.notifications.remove(index)["params"].clone();
            }
            let message = read_message(&mut self.output).unwrap().unwrap();
            self.notifications.push(message);
        }
    }
    fn open_clock(&mut self) {
        self.notify(
            "textDocument/didOpen",
            json!({"textDocument":{"uri":CLOCK_URI,"languageId":"typescript","version":1,"text":CLOCK_SOURCE}}),
        );
    }
    fn stop(&mut self) {
        assert!(self.request("shutdown", Value::Null).get("error").is_none());
        self.notify("exit", Value::Null);
        assert!(self.child.wait().unwrap().success());
    }
}
impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
#[test]
fn document_lifecycle_incremental_unicode_edit_and_hover() {
    let mut server = Server::start();
    let uri = "file:///state-lens-tests/clock.ts";
    let source = "// 😀\r\nfunction clock() { return Date.now(); }\r\n";
    server.notify(
        "textDocument/didOpen",
        json!({"textDocument":{"uri":uri,"languageId":"typescript","version":1,"text":source}}),
    );
    let before = server.request("stateLens/ranges", json!({"textDocument":{"uri":uri}}));
    assert_eq!(before["result"]["findings"].as_array().unwrap().len(), 1);
    let start = source.find("Date.now()").unwrap();
    let end = start + "Date.now()".len();
    let hover = server.request(
        "textDocument/hover",
        json!({"textDocument":{"uri":uri},"position":position(source,start)}),
    );
    assert!(hover["result"]["contents"]["value"]
        .as_str()
        .unwrap()
        .contains("Clock"));
    server.notify("textDocument/didChange",json!({"textDocument":{"uri":uri,"version":2},"contentChanges":[{"range":{"start":position(source,start),"end":position(source,end)},"text":"1"}]}));
    let after = server.request("stateLens/ranges", json!({"textDocument":{"uri":uri}}));
    assert_eq!(after["result"]["version"], 2);
    assert!(after["result"]["findings"].as_array().unwrap().is_empty());
    server.notify(
        "textDocument/didChange",
        json!({"textDocument":{"uri":uri,"version":1},"contentChanges":[{"text":source}]}),
    );
    assert_eq!(
        server.request("stateLens/ranges", json!({"textDocument":{"uri":uri}}))["result"]
            ["version"],
        2
    );
    server.notify("textDocument/didClose", json!({"textDocument":{"uri":uri}}));
    assert!(server
        .request("stateLens/ranges", json!({"textDocument":{"uri":uri}}))
        .get("error")
        .is_some());
    server.stop();
}
#[test]
fn malformed_and_oversized_messages_are_rejected() {
    assert!(read_message(&mut std::io::Cursor::new(
        b"Content-Length: 999999999\r\n\r\n"
    ))
    .is_err());
    assert!(read_message(&mut std::io::Cursor::new(b"Content-Length: 1\r\n\r\nx")).is_err());
}
#[test]
fn cli_and_server_share_findings() {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/typescript/clock.ts");
    let output = Command::new(env!("CARGO_BIN_EXE_state-lens"))
        .args(["scan", path.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(output.status.success());
    let cli: Value = serde_json::from_slice(&output.stdout).unwrap();
    let uri = url::Url::from_file_path(&path).unwrap().to_string();
    let mut server = Server::start();
    server.notify("textDocument/didOpen",json!({"textDocument":{"uri":uri,"languageId":"typescript","version":1,"text":std::fs::read_to_string(path).unwrap()}}));
    let report = server.request("stateLens/ranges", json!({"textDocument":{"uri":uri}}));
    let cli_finding = &cli["documents"][0]["findings"][0];
    let editor_finding = &report["result"]["findings"][0]["finding"];
    let cli_snapshot = cli_finding["state_trace"]["snapshot_id"].as_str().unwrap();
    let editor_snapshot = editor_finding["state_trace"]["snapshot_id"]
        .as_str()
        .unwrap();
    assert_ne!(cli_snapshot, editor_snapshot);
    assert_eq!(
        serde_json::to_string(cli_finding)
            .unwrap()
            .replace(cli_snapshot, "SNAPSHOT"),
        serde_json::to_string(editor_finding)
            .unwrap()
            .replace(editor_snapshot, "SNAPSHOT")
    );
    server.stop();
}
#[test]
fn diagnostics_can_be_disabled() {
    let mut server = Server::start_with(json!({"diagnostics":false}));
    server.open_clock();
    thread::sleep(Duration::from_millis(50));
    server.request(
        "stateLens/ranges",
        json!({"textDocument":{"uri":CLOCK_URI}}),
    );
    assert!(server.notifications.iter().all(|n| n["method"] != PUBLISH));
    server.stop();
}
#[test]
fn diagnostics_track_versions_and_clear_on_close() {
    let mut server = Server::start();
    server.open_clock();
    let first = server.published(CLOCK_URI);
    assert_eq!(first["version"], 1);
    let diagnostic = &first["diagnostics"][0];
    assert_eq!(diagnostic["severity"], 3);
    assert_eq!(diagnostic["source"], "state-lens");
    assert!(diagnostic["codeDescription"]["href"]
        .as_str()
        .unwrap()
        .ends_with("/mutated-state/time-money-entropy/"));
    let start = CLOCK_SOURCE.find("Date.now()").unwrap();
    let end = start + "Date.now()".len();
    assert_eq!(
        diagnostic["range"]["start"],
        json!(position(CLOCK_SOURCE, start))
    );
    server.notify("textDocument/didChange",json!({"textDocument":{"uri":CLOCK_URI,"version":2},"contentChanges":[{"range":{"start":position(CLOCK_SOURCE,start),"end":position(CLOCK_SOURCE,end)},"text":"1"}]}));
    let second = server.published(CLOCK_URI);
    assert_eq!(second["version"], 2);
    assert!(second["diagnostics"].as_array().unwrap().is_empty());
    server.notify("textDocument/didChange",json!({"textDocument":{"uri":CLOCK_URI,"version":3},"contentChanges":[{"text":CLOCK_SOURCE}]}));
    assert_eq!(server.published(CLOCK_URI)["version"], 3);
    server.notify(
        "textDocument/didClose",
        json!({"textDocument":{"uri":CLOCK_URI}}),
    );
    assert!(server.published(CLOCK_URI)["diagnostics"]
        .as_array()
        .unwrap()
        .is_empty());
    server.stop();
}
#[test]
fn configuration_toggles_diagnostics() {
    let mut server = Server::start();
    server.open_clock();
    server.notify(
        "workspace/didChangeConfiguration",
        json!({"settings":{"stateLens":{"diagnostics":true}}}),
    );
    assert_eq!(
        server.published(CLOCK_URI)["diagnostics"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    server.notify(
        "workspace/didChangeConfiguration",
        json!({"settings":{"stateLens":{"diagnostics":false}}}),
    );
    assert!(server.published(CLOCK_URI)["diagnostics"]
        .as_array()
        .unwrap()
        .is_empty());
    server.stop();
}
#[test]
fn inlay_hints_match_annotations_and_requested_ranges() {
    let mut server = Server::start();
    server.open_clock();
    let hints = server.request(
        "textDocument/inlayHint",
        json!({"textDocument":{"uri":CLOCK_URI},"range":{"start":{"line":0,"character":0},"end":{"line":99,"character":0}}}),
    );
    let hints = hints["result"].as_array().unwrap();
    assert_eq!(hints.len(), 1);
    assert_eq!(hints[0]["label"], "◆ Mutacious");
    assert_eq!(
        hints[0]["position"],
        json!(position(
            CLOCK_SOURCE,
            CLOCK_SOURCE.find("Date.now()").unwrap()
        ))
    );
    let snapshot = server.request(
        "stateLens/ranges",
        json!({"textDocument":{"uri":CLOCK_URI}}),
    );
    assert!(snapshot["result"]["annotations"].as_array().unwrap().len() > hints.len());
    assert_eq!(hints[0]["data"]["findings"], json!([0]));
    let empty = server.request("textDocument/inlayHint", json!({"textDocument":{"uri":CLOCK_URI}, "range":{"start":{"line":0,"character":0},"end":{"line":0,"character":1}}}));
    assert!(empty["result"].as_array().unwrap().is_empty());
    server.stop();
}

#[test]
fn hover_guide_links_respect_client_markup_support() {
    let uri = "file:///examples/mutated-state/for-loop-control-flow/example.ts";
    let url = "https://badsoftware.untra.io/en/mutated-state/time-money-entropy/";
    for (capabilities, kind, link) in [
        (
            json!({"textDocument":{"hover":{"contentFormat":["markdown","plaintext"]}}}),
            "markdown",
            format!("[Guide](<{url}>)"),
        ),
        (
            json!({"textDocument":{"hover":{"contentFormat":["plaintext"]}}}),
            "plaintext",
            format!("Guide: {url}"),
        ),
        (json!({}), "plaintext", format!("Guide: {url}")),
    ] {
        let mut server = Server::start_with_capabilities(json!({"diagnostics":true}), capabilities);
        server.notify("textDocument/didOpen", json!({"textDocument":{"uri":uri,"languageId":"typescript","version":1,"text":CLOCK_SOURCE}}));
        let diagnostic = server.published(uri);
        assert_eq!(diagnostic["diagnostics"][0]["codeDescription"]["href"], url);
        let hover = server.request("textDocument/hover",json!({"textDocument":{"uri":uri},"position":position(CLOCK_SOURCE,CLOCK_SOURCE.find("Date.now()").unwrap())}));
        assert_eq!(hover["result"]["contents"]["kind"], kind);
        let value = hover["result"]["contents"]["value"].as_str().unwrap();
        assert_eq!(value.matches(&link).count(), 1);
        assert!(!value.contains("/for-loop-control-flow/"));
        for removed in ["Susceptibility", "Related taxonomy", "bytes", "syntax"] {
            assert!(!value.contains(removed));
            assert!(!diagnostic["diagnostics"][0]["message"]
                .as_str()
                .unwrap()
                .contains(removed));
        }
        server.stop();
    }
}

#[test]
fn client_trace_notification_does_not_log_an_error() {
    let mut server = Server::start();
    server.notify("$/setTrace", json!({"value":"off"}));
    server.open_clock();
    server.request(
        "stateLens/ranges",
        json!({"textDocument":{"uri":CLOCK_URI}}),
    );
    assert!(!server.notifications.iter().any(|message| {
        matches!(
            message["method"].as_str(),
            Some("window/logMessage" | "window/showMessage")
        ) && matches!(message["params"]["type"].as_u64(), Some(1 | 2))
    }));
    server.stop();
}

#[test]
fn division_warning_links_and_clears_after_guard() {
    let mut server = Server::start();
    let uri = "file:///division.ts";
    server.notify("textDocument/didOpen", json!({"textDocument":{"uri":uri,"languageId":"typescript","version":1,"text":"const d = 0; const x = 1 / d;"}}));
    let published = server.published(uri);
    let diagnostic = published["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["code"].as_str().unwrap().ends_with("divide-by-zero"))
        .unwrap();
    assert_eq!(diagnostic["severity"], 2);
    assert!(diagnostic["codeDescription"]["href"]
        .as_str()
        .unwrap()
        .ends_with("/unstructured-state/divide-by-zero/"));
    server.notify("textDocument/didChange", json!({"textDocument":{"uri":uri,"version":2},"contentChanges":[{"text":"const d = 0; const x = d === 0 ? null : 1 / d;"}]}));
    let published = server.published(uri);
    assert_eq!(published["version"], 2);
    assert!(published["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .all(|d| !d["code"].as_str().unwrap().ends_with("divide-by-zero")));
    server.stop();
}

#[test]
fn check_configuration_removes_and_restores_findings() {
    let mut server = Server::start();
    server.open_clock();
    for checks in [json!(["time-money-entropy"]), json!([])] {
        server.notify(
            "workspace/didChangeConfiguration",
            json!({"settings":{"stateLens":{"disabledChecks":checks}}}),
        );
        let snapshot = server.request(
            "stateLens/ranges",
            json!({"textDocument":{"uri":CLOCK_URI}}),
        );
        assert_eq!(
            snapshot["result"]["findings"]
                .as_array()
                .unwrap()
                .is_empty(),
            !checks.as_array().unwrap().is_empty()
        );
    }
    server.stop();
}

const ALIAS_FIXTURE: &str =
    "fixtures/rules/aliasing-mutable-defaults/typescript/shallow-copy-nested/failing.ts";
const ALIAS_CODE: &str = "typescript.mutated-state.aliasing-mutable-defaults";

fn alias_fixture() -> (String, String) {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(ALIAS_FIXTURE);
    (
        url::Url::from_file_path(&path).unwrap().to_string(),
        std::fs::read_to_string(path).unwrap(),
    )
}

#[test]
fn alias_diagnostic_carries_sharing_write_and_observed_read_roles() {
    let (uri, source) = alias_fixture();
    let mut server = Server::start();
    server.notify(
        "textDocument/didOpen",
        json!({"textDocument":{"uri":uri,"languageId":"typescript","version":1,"text":source}}),
    );
    let published = server.published(&uri);
    let diagnostic = published["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["code"] == ALIAS_CODE && d["data"]["mechanism"] == "shallow-copy-nested")
        .expect("alias diagnostic");
    assert_eq!(
        diagnostic["severity"], 2,
        "declared readonly requirement promotes to Warning"
    );
    let roles: Vec<&str> = diagnostic["relatedInformation"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["message"].as_str().unwrap().split(':').next().unwrap())
        .collect();
    for role in ["sharing origin", "write", "observed read"] {
        assert!(roles.contains(&role), "{role} missing from {roles:?}");
    }
    let trace = &diagnostic["data"]["state_trace"];
    assert_eq!(trace["invalidation_status"], "invalidated");
    assert_eq!(trace["requirement"]["kind"], "declared-readonly");
    let start = position(&source, source.find("testConfig.db.host").unwrap());
    let hover = server.request(
        "textDocument/hover",
        json!({"textDocument":{"uri":uri},"position":start}),
    );
    let text = hover["result"]["contents"]["value"].as_str().unwrap();
    assert!(text.contains("Object-identity path"), "{text}");
    let fixed = source.replace(
        "{ ...prodConfig, name: \"test\" }",
        "{ ...prodConfig, name: \"test\", db: { ...prodConfig.db } }",
    );
    server.notify(
        "textDocument/didChange",
        json!({"textDocument":{"uri":uri,"version":2},"contentChanges":[{"text":fixed}]}),
    );
    let published = server.published(&uri);
    assert_eq!(published["version"], 2);
    assert!(published["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .all(|d| d["data"]["mechanism"] != "shallow-copy-nested"));
    server.stop();
}

#[test]
fn ranges_expose_discontinuous_alias_blast_radius_matching_cli() {
    let (uri, source) = alias_fixture();
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(ALIAS_FIXTURE);
    let output = Command::new(env!("CARGO_BIN_EXE_state-lens"))
        .args(["scan", path.to_str().unwrap()])
        .output()
        .unwrap();
    let cli: Value = serde_json::from_slice(&output.stdout).unwrap();
    let mut server = Server::start();
    server.notify(
        "textDocument/didOpen",
        json!({"textDocument":{"uri":uri,"languageId":"typescript","version":1,"text":source}}),
    );
    let report = server.request("stateLens/ranges", json!({"textDocument":{"uri":uri}}));
    let entry = report["result"]["findings"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["finding"]["resolution"] == "object-identity")
        .unwrap();
    let blast = entry["blastRadius"].as_array().unwrap();
    assert!(
        blast.len() >= 3,
        "origin, write and affected use stay separate: {blast:?}"
    );
    let cli_finding = cli["documents"][0]["findings"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["resolution"] == "object-identity")
        .unwrap();
    let normalize = |f: &Value| {
        let snapshot = f["state_trace"]["snapshot_id"]
            .as_str()
            .unwrap()
            .to_string();
        serde_json::to_string(f)
            .unwrap()
            .replace(&snapshot, "SNAPSHOT")
    };
    assert_eq!(normalize(cli_finding), normalize(&entry["finding"]));
    server.stop();
}

#[test]
fn rule_catalog_lists_every_language_cell_with_reasons() {
    let mut server = Server::start();
    let response = server.request("stateLens/rules", json!({}));
    let rows = response["result"]["rules"].as_array().unwrap();
    let rust_borrow = rows
        .iter()
        .find(|r| {
            r["defect"] == "aliasing-mutable-defaults"
                && r["mechanism"] == "repeated-element"
                && r["language"] == "rust"
        })
        .expect("rust cell is defined even though the language prevents the defect");
    assert_eq!(rust_borrow["status"], "not-applicable");
    assert!(rust_borrow["guarantee"]
        .as_str()
        .unwrap()
        .contains("Borrow checker"));
    let typescript_types = rows
        .iter()
        .find(|r| {
            r["defect"] == "type-errors"
                && r["mechanism"] == "undeclared-member-access"
                && r["language"] == "typescript"
        })
        .unwrap();
    assert_eq!(typescript_types["status"], "not-applicable");
    let javascript_types = rows
        .iter()
        .find(|r| {
            r["defect"] == "type-errors"
                && r["mechanism"] == "undeclared-member-access"
                && r["language"] == "javascript"
        })
        .unwrap();
    assert_ne!(javascript_types["status"], "not-applicable");
    server.stop();
}

#[test]
fn shared_state_capability_and_diagnostic_evidence_are_additive() {
    let mut server = Server::start();
    let uri = "file:///state-lens-tests/shared.ts";
    server.notify("textDocument/didOpen", json!({"textDocument":{"uri":uri,"languageId":"typescript","version":1,"text":"const state = { count: 2 }; async function buy() { const saved = state.count; await persist(); state.count = saved - 1; }"}}));
    let diagnostics = server.published(uri);
    let finding = diagnostics["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["data"]["shared_state"]["relationship"] == "read-suspend-write")
        .unwrap();
    assert_eq!(finding["severity"], 3);
    assert_eq!(finding["data"]["shared_state"]["source_uri"], uri);
    assert!(finding["relatedInformation"].as_array().unwrap().len() >= 3);
}

#[test]
fn progress_reports_real_work_and_skips_cached_reports() {
    for diagnostics in [false, true] {
        let mut server = Server::start_with(
            json!({"analysisProgress":true,"partialResults":true,"diagnostics":diagnostics,"disabledChecks":["var-let-mut"]}),
        );
        server.open_clock();
        if diagnostics {
            server.published(CLOCK_URI);
        }
        let params = json!({"textDocument":{"uri":CLOCK_URI}});
        assert!(server
            .request("stateLens/ranges", params.clone())
            .get("error")
            .is_none());
        let local = server
            .notifications
            .iter()
            .position(|n| n["method"] == "stateLens/localBatch")
            .unwrap();
        let snapshot = &server.notifications[local]["params"];
        assert_eq!(snapshot["uri"], CLOCK_URI);
        assert_eq!(snapshot["version"], 1);
        assert_eq!(
            snapshot["generation"],
            server
                .notifications
                .iter()
                .find(|n| n["method"] == "stateLens/analysisProgress")
                .unwrap()["params"]["run"]
        );
        assert!(!snapshot["findings"].as_array().unwrap().is_empty());
        let events: Vec<_> = server
            .notifications
            .iter()
            .filter(|n| n["method"] == "stateLens/analysisProgress")
            .map(|n| &n["params"])
            .collect();
        let total = events.last().unwrap()["total"].as_u64().unwrap();
        assert_eq!(events.len() as u64, total + 1);
        let steps: Vec<_> = events[0]["steps"]
            .as_array()
            .expect("first event carries the step plan")
            .iter()
            .map(|s| s.as_str().unwrap())
            .collect();
        assert_eq!(steps.len() as u64, total);
        assert!(!steps.contains(&"var-let-mut"));
        assert!(events[1..].iter().all(|event| event.get("steps").is_none()));
        for (index, event) in events.iter().enumerate() {
            if let Some(step) = steps.get(index) {
                assert_eq!(event["rule"], *step);
            }
            assert_eq!(event["completed"], index);
            assert_eq!(event["total"], total);
            assert_eq!(event["uri"], CLOCK_URI);
            assert_eq!(event["version"], 1);
            assert_ne!(event["rule"], "var-let-mut");
        }
        server.notifications.clear();
        server.request("stateLens/ranges", params);
        assert!(server
            .notifications
            .iter()
            .all(|n| n["method"] != "stateLens/analysisProgress"));
        server.stop();
    }
}

#[test]
fn noise_level_and_lens_view_filter_findings_and_annotations() {
    let uri = "file:///state-lens-tests/noise_filter.js";
    let source = "let globalCount = 0;\nfunction pureLocal(n) { let i = 0; i += 1; return i + n; }\nfunction mutateOuter() { globalCount += 1; return Date.now(); }\n";
    let mut server = Server::start_with(json!({"noiseLevel": "impure", "lensView": "all"}));
    server.notify(
        "textDocument/didOpen",
        json!({"textDocument":{"uri":uri,"languageId":"javascript","version":1,"text":source}}),
    );
    let impure = server.request("stateLens/ranges", json!({"textDocument":{"uri":uri}}));
    let impure_findings = impure["result"]["findings"].as_array().unwrap();
    assert!(
        impure_findings
            .iter()
            .all(|f| f["finding"]["tier"] != "local-signal"),
        "impure mode should omit local-signal findings"
    );
    assert!(
        impure_findings
            .iter()
            .any(|f| f["finding"]["defect"] == "time-money-entropy"),
        "impure mode should retain observable nondeterminism"
    );

    // Switch to compounds mode: omits non-compound observable findings
    server.notify(
        "workspace/didChangeConfiguration",
        json!({"settings":{"stateLens":{"noiseLevel":"compounds","lensView":"all"}}}),
    );
    let compounds = server.request("stateLens/ranges", json!({"textDocument":{"uri":uri}}));
    let compound_findings = compounds["result"]["findings"].as_array().unwrap();
    assert!(
        compound_findings
            .iter()
            .all(|f| f["finding"]["tier"] == "compound-or-confirmed"),
        "compounds mode should only include compound-or-confirmed findings"
    );

    // Switch to all mode + mutated-state lens: includes local let i = 0 and only mutated-state family
    server.notify(
        "workspace/didChangeConfiguration",
        json!({"settings":{"stateLens":{"noiseLevel":"all","lensView":"mutated-state"}}}),
    );
    let mutated = server.request("stateLens/ranges", json!({"textDocument":{"uri":uri}}));
    let mutated_findings = mutated["result"]["findings"].as_array().unwrap();
    assert!(
        mutated_findings
            .iter()
            .any(|f| f["finding"]["tier"] == "local-signal"
                && f["finding"]["defect"] == "var-let-mut"),
        "all mode should include local-signal var-let-mut findings"
    );
    assert!(
        mutated_findings
            .iter()
            .all(|f| f["finding"]["family"] == "mutated-state"),
        "mutated-state lensView should only emit mutated-state findings"
    );
    server.stop();
}

#[test]
fn deeply_nested_javascript_does_not_stack_overflow() {
    let mut expr = String::from("a");
    for i in 0..400 {
        expr.push_str(&format!(" && x{i}"));
    }
    let source = format!("function deep(a) {{ let r = {expr}; return r; }}\n");
    let mut engine = state_lens::analysis::Engine::new().unwrap();
    engine
        .set("file:///deep.js".into(), "javascript", source, Some(1))
        .unwrap();
    let report = engine.analyze();
    assert_eq!(report.documents.len(), 1);
}
