use crate::{
    analysis::{language_name, Engine},
    model::{
        byte_offset, position, DocumentReport, Evidence, Finding, LensView, LineIndex, NoiseLevel,
        Position, Report, Span,
    },
};
use anyhow::{bail, Context, Result};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    io::{self, BufRead, Write},
    path::PathBuf,
    sync::{
        atomic::{AtomicU64, Ordering},
        mpsc, Arc,
    },
    thread,
    time::Duration,
};
use url::Url;

const INDEX_IDLE_MS: u64 = 2;
const MAX_MESSAGE: usize = 16 * 1024 * 1024;
const SOURCE: &str = "state-lens";
const SITE_ORIGIN: &str = "https://badsoftware.untra.io";
const SITE_LOCALE: &str = "en";
const GUIDE_LINK_LABEL: &str = "Guide";
const SEVERITY_INFORMATION: u8 = 3;
const SEVERITY_WARNING: u8 = 2;
const INLAY_MARKER: &str = "◆";
const SUPERSEDED: &str = "analysis superseded by document changes";
const CONTENT_MODIFIED: i64 = -32801;
const INTERNAL_ERROR: i64 = -32603;
const DOCUMENT_CHANGES: [&str; 5] = [
    "textDocument/didOpen",
    "textDocument/didChange",
    "textDocument/didClose",
    "workspace/didChangeWatchedFiles",
    "workspace/didChangeConfiguration",
];
pub fn read_message(reader: &mut impl BufRead) -> Result<Option<Value>> {
    let mut length = None;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line)? == 0 {
            return Ok(None);
        }
        if line == "\r\n" || line == "\n" {
            break;
        }
        if let Some((name, value)) = line.split_once(':') {
            if name.eq_ignore_ascii_case("Content-Length") {
                length = Some(value.trim().parse::<usize>()?);
            }
        }
    }
    let length = length.context("missing Content-Length")?;
    if length > MAX_MESSAGE {
        bail!("message too large");
    }
    let mut bytes = vec![0; length];
    reader.read_exact(&mut bytes)?;
    Ok(Some(serde_json::from_slice(&bytes)?))
}
const INTERACTIVE_BATCH_BUDGET: Duration = Duration::from_secs(1);

fn compact_finding(finding: &Finding, compact_trace: bool) -> Finding {
    let mut out = finding.clone();
    if compact_trace {
        if let Some(trace) = &mut out.state_trace {
            trace.operations.clear();
            trace.edges.clear();
        }
    }
    out
}

fn filter_document(
    document: &DocumentReport,
    noise: NoiseLevel,
    lens: LensView,
) -> DocumentReport {
    let compact_trace = noise != NoiseLevel::All;
    let mut index_map: Vec<Option<usize>> = vec![None; document.findings.len()];
    let mut findings = Vec::new();
    for (old_idx, finding) in document.findings.iter().enumerate() {
        if noise.includes(finding.tier) && lens.includes_family(&finding.family) {
            index_map[old_idx] = Some(findings.len());
            findings.push(compact_finding(finding, compact_trace));
        }
    }
    let mut annotations = Vec::new();
    for annotation in &document.annotations {
        if !lens.includes_category(annotation.category) {
            continue;
        }
        let mapped: Vec<usize> = annotation
            .findings
            .iter()
            .filter_map(|&idx| index_map.get(idx).copied().flatten())
            .collect();
        if mapped.is_empty() {
            continue;
        }
        let mut copy = annotation.clone();
        copy.findings = mapped;
        annotations.push(copy);
    }
    DocumentReport {
        state_graph: None,
        annotations,
        uri: document.uri.clone(),
        language: document.language.clone(),
        source_hash: document.source_hash.clone(),
        version: document.version,
        functions: document.functions.clone(),
        findings,
        unresolved: document.unresolved.clone(),
        parse_errors: document.parse_errors,
    }
}

fn lsp_range_indexed(index: &LineIndex, source: &str, range: Span) -> Value {
    json!({"start":index.position(source,range.start),"end":index.position(source,range.end)})
}

fn ranges(
    document: &DocumentReport,
    source: &str,
    generation: u64,
    noise: NoiseLevel,
    lens: LensView,
) -> Value {
    let filtered = filter_document(document, noise, lens);
    let line_index = LineIndex::new(source);
    let findings: Vec<_> = filtered
        .findings
        .iter()
        .map(|f| {
            json!({
                "finding": f,
                "triggerRange": lsp_range_indexed(&line_index, source, f.trigger),
                "blastRadius": f.blast_radius.iter().map(|s| lsp_range_indexed(&line_index, source, *s)).collect::<Vec<_>>(),
                "functionRange": f.function.map(|s| lsp_range_indexed(&line_index, source, s))
            })
        })
        .collect();
    let annotations: Vec<_> = filtered
        .annotations
        .iter()
        .map(|a| {
            json!({
                "depth": a.depth,
                "category": a.category,
                "target": a.target,
                "range": lsp_range_indexed(&line_index, source, a.range),
                "position": line_index.position(source, a.position),
                "label": a.label,
                "functionRange": a.function.map(|f| lsp_range_indexed(&line_index, source, f)),
                "findings": a.findings
            })
        })
        .collect();
    let functions: Vec<_> = filtered
        .functions
        .iter()
        .map(|f| {
            json!({
                "name": f.name,
                "range": lsp_range_indexed(&line_index, source, f.range),
                "body": lsp_range_indexed(&line_index, source, f.body)
            })
        })
        .collect();
    json!({
        "schemaVersion": crate::model::SCHEMA_VERSION,
        "generation": generation,
        "uri": filtered.uri,
        "version": filtered.version,
        "sourceHash": filtered.source_hash,
        "findings": findings,
        "annotations": annotations,
        "functions": functions,
        "unresolved": filtered.unresolved,
        "parseErrors": filtered.parse_errors
    })
}

fn report_for_client(
    engine: &mut Engine,
    enabled: bool,
    partial: bool,
    noise: NoiseLevel,
    lens: LensView,
    incoming: &AtomicU64,
    processed: u64,
) -> std::sync::Arc<crate::model::Report> {
    if !enabled {
        return engine.report();
    }
    let run = engine.generation;
    let mut checkpoint = |document: &crate::model::DocumentReport, source: &str| {
        if incoming.load(Ordering::SeqCst) == processed {
            let _ = send(
                json!({"jsonrpc":"2.0","method":"stateLens/localBatch","params":ranges(document, source, run, noise, lens)}),
            );
        }
    };
    engine.report_with_batches(&mut |uri, version, completed, total, rule, steps| {
        if incoming.load(Ordering::SeqCst) != processed { return; }
        let mut params = json!({"uri":uri,"version":version,"run":run,"completed":completed,"total":total,"rule":rule});
        if !steps.is_empty() { params["steps"] = json!(steps); }
        let _ = send(json!({"jsonrpc":"2.0","method":"stateLens/analysisProgress","params":params}));
    }, if partial { Some(&mut checkpoint) } else { None }, partial.then_some(INTERACTIVE_BATCH_BUDGET))
}

fn send(value: Value) -> Result<()> {
    let bytes = serde_json::to_vec(&value)?;
    let mut out = io::stdout().lock();
    write!(out, "Content-Length: {}\r\n\r\n", bytes.len())?;
    out.write_all(&bytes)?;
    out.flush()?;
    Ok(())
}
fn path(uri: &str) -> Option<PathBuf> {
    Url::parse(uri).ok()?.to_file_path().ok()
}
fn lsp_range(source: &str, range: Span) -> Value {
    json!({"start":position(source,range.start),"end":position(source,range.end)})
}
fn evidence_location(engine: &Engine, evidence: &Evidence, label: &str) -> Option<Value> {
    let source = engine.source(&evidence.uri)?;
    source.get(evidence.range.start..evidence.range.end)?;
    Some(json!({
        "location":{"uri":evidence.uri,"range":lsp_range(source,evidence.range)},
        "message":format!("{label}: {}", evidence.rule_id)
    }))
}
fn defect_guide_url(family: &str, defect: &str) -> String {
    let mut url = Url::parse(SITE_ORIGIN).expect("valid site origin");
    url.path_segments_mut()
        .expect("site origin supports paths")
        .extend([SITE_LOCALE, family, defect, ""]);
    url.into()
}
fn finding_guide_url(finding: &Finding) -> String {
    if let Some(compound) = &finding.compound {
        let mut url = Url::parse(SITE_ORIGIN).expect("valid site origin");
        url.path_segments_mut()
            .expect("site origin supports paths")
            .extend([
                SITE_LOCALE,
                "compound-defects",
                &compound.class,
                &finding.defect,
                "",
            ]);
        url.into()
    } else {
        defect_guide_url(&finding.family, &finding.defect)
    }
}

fn markdown_text(value: &str) -> String {
    let mut escaped = String::new();
    for character in value.chars() {
        if character.is_ascii_punctuation() {
            escaped.push('\\');
        }
        escaped.push(character);
    }
    escaped
}
fn short_explanation(finding: &Finding) -> &str {
    match finding.explanation.as_str() {
        "Mutable binding; local mutation does not imply observable impurity." => "Mutable binding.",
        explanation => explanation,
    }
}
fn object_identity(finding: &Finding) -> bool {
    finding.resolution == crate::aliasing::RESOLUTION
}
fn warning(finding: &Finding) -> bool {
    if finding.origin == "direct"
        && finding
            .shared_state
            .as_ref()
            .and_then(|s| s.synchronization.as_ref())
            .is_some_and(|s| s.assessment == crate::mutex::Assessment::Misuse)
    {
        return true;
    }
    if finding.family == "unstructured-state" && finding.defect == "missing-undefined-returns" {
        return finding.state_trace.as_ref().is_some_and(|trace| {
            trace.evidence_level == crate::state::EvidenceLevel::FeasibleUnderModel
                && trace
                    .requirement
                    .as_ref()
                    .is_some_and(|r| r.kind == "producer-result")
        });
    }
    if object_identity(finding) {
        return finding.state_trace.as_ref().is_some_and(|t| {
            t.requirement.is_some()
                && t.evidence_level == crate::state::EvidenceLevel::FeasibleUnderModel
        });
    }
    finding
        .division_risk
        .as_ref()
        .is_some_and(|r| r.confidence != "candidate")
}
fn alias_summary(finding: &Finding, trace: &crate::state::StateTrace) -> String {
    let mechanism = finding.mechanism.as_deref().unwrap_or_default();
    let level = serde_json::to_value(trace.evidence_level)
        .ok()
        .and_then(|v| v.as_str().map(str::to_owned))
        .unwrap_or_default();
    let requirement = match &trace.requirement {
        Some(r) => format!("Declared requirement ({}) is violated by this write.", r.kind),
        None => "No declared isolation requirement: this is a state relationship, not a confirmed defect.".into(),
    };
    format!(
        "\n\nObject-identity path ({mechanism}, {level}): {} sharing origin(s) → write → {} affected use(s). {requirement}",
        trace.origins.len(),
        trace.affected_uses.len()
    )
}
fn hover_description(finding: &Finding, markdown: bool) -> String {
    let mut description = format!("{}: {}", finding.defect, short_explanation(finding));
    if let Some(shared) = &finding.shared_state {
        description.push_str(&format!("\n\nShared-state evidence: {}. Static sites: {} declarations, {} launches/compositions, {} suspensions. Runtime fan-out: {}. Events: {}. {}",
            shared.evidence_level, shared.sites.declarations, shared.sites.launches, shared.sites.suspensions,
            if shared.sites.dynamic_fan_out { "unknown" } else { "not inferred" },
            shared.events.iter().map(|e| e.kind.as_str()).collect::<Vec<_>>().join(" → "), shared.assumptions.join(" ")));
    }
    if let Some(trace) = finding
        .state_trace
        .as_ref()
        .filter(|_| object_identity(finding))
    {
        description.push_str(&alias_summary(finding, trace));
    } else if let Some(trace) = &finding.state_trace {
        if !trace.origins.is_empty() {
            description.push_str(if finding.resolution == crate::unstructured::RESOLUTION || finding.defect == "missing-undefined-returns" { "\n\nInput/output evidence: origin → affected use. See the requirement and analysis assumptions." } else { "\n\nCandidate state path: reaching assignment → affected read. Path feasibility is unresolved." });
        }
        if let Some(condition) = &trace.required_condition {
            description.push_str("\n\nRequired condition: ");
            description.push_str(condition);
        }
    }
    let url = finding_guide_url(finding);
    if markdown {
        format!(
            "{}\n\n[{GUIDE_LINK_LABEL}](<{url}>)",
            markdown_text(&description)
        )
    } else {
        format!("{description}\n\n{GUIDE_LINK_LABEL}: {url}")
    }
}
fn diagnostics(
    engine: &Engine,
    report: &Report,
    uri: &str,
    noise: NoiseLevel,
    lens: LensView,
) -> Option<Value> {
    let document = report.documents.iter().find(|d| d.uri == uri)?;
    let source = engine.source(uri)?;
    let filtered = filter_document(document, noise, lens);
    let line_index = LineIndex::new(source);
    let items: Vec<_> = filtered
        .findings
        .iter()
        .map(|f| {
            let related: Vec<_> = f
                .call_path
                .iter()
                .filter_map(|e| evidence_location(engine, e, "call path"))
                .chain(
                    f.evidence
                        .iter()
                        .filter_map(|e| evidence_location(engine, e, "evidence")),
                )
                .chain(
                    f.compound
                        .iter()
                        .flat_map(|c| c.ingredients.iter())
                        .filter_map(|e| evidence_location(engine, e, "ingredient")),
                )
                .chain(f.state_trace.iter().flat_map(|trace| trace.origins.iter()).filter_map(|location| {
                    let evidence = Evidence { uri: location.uri.clone(), range: location.range, rule_id: f.rule_id.clone() };
                    evidence_location(engine, &evidence, if object_identity(f) { "sharing origin" } else { "candidate reaching assignment" })
                }))
                .chain(f.state_trace.iter().filter(|_| object_identity(f)).flat_map(|trace| {
                    trace.invalidations.iter().map(|l| (l, "write")).chain(trace.affected_uses.iter().map(|l| (l, "observed read")))
                }).filter_map(|(location, label)| {
                    let evidence = Evidence { uri: location.uri.clone(), range: location.range, rule_id: f.rule_id.clone() };
                    evidence_location(engine, &evidence, label)
                }))
                .collect();
            json!({
                "range":lsp_range_indexed(&line_index,source,f.trigger),
                "severity":if warning(f) { SEVERITY_WARNING } else { SEVERITY_INFORMATION },
                "source":SOURCE,
                "code":f.rule_id,
                "codeDescription":{"href":finding_guide_url(f)},
                "message":format!("{}: {}", f.defect, short_explanation(f)),
                "relatedInformation":related,
                "data":{"tier":f.tier,"shared_state":f.shared_state,"state_trace":f.state_trace,"division_risk":f.division_risk,"family":f.family,"origin":f.origin,"effect":f.effect,"compound":f.compound,"mechanism":f.mechanism}
            })
        })
        .collect();
    Some(json!({"uri":uri,"version":filtered.version,"diagnostics":items}))
}
fn inlay_hints(
    report: &Report,
    source: &str,
    uri: &str,
    start: Position,
    end: Position,
    noise: NoiseLevel,
    lens: LensView,
) -> Value {
    let Some(document) = report.documents.iter().find(|d| d.uri == uri) else {
        return json!([]);
    };
    let filtered = filter_document(document, noise, lens);
    let line_index = LineIndex::new(source);
    let hints: Vec<_> = crate::annotations::coalesce(&filtered, source).iter().filter(|a| { let pos = line_index.position(source, a.position); (start.line, start.character) <= (pos.line, pos.character) && (pos.line, pos.character) <= (end.line, end.character) }).map(|annotation| {
        let label = serde_json::to_value(annotation.label).unwrap_or(Value::String("State".into()));
        let evidence: Vec<_> = annotation.findings.iter().filter_map(|&index| filtered.findings.get(index).map(|f| f.explanation.as_str())).collect();
        json!({ "position": line_index.position(source, annotation.position), "label": format!("{INLAY_MARKER} {}", label.as_str().unwrap_or("State")),
            "paddingLeft":true, "paddingRight":true, "tooltip": evidence.join("\n"), "data": annotation })
    }).collect();
    json!(hints)
}
fn selected_settings(settings: &Value) -> &Value {
    let selected = if crate::analysis::SUPPORTED_LANGUAGES.len() == 1 {
        &settings["stateLens"][crate::analysis::SUPPORTED_LANGUAGES[0]]
    } else {
        &settings["stateLens"]
    };
    let dotted = crate::analysis::SUPPORTED_LANGUAGES
        .first()
        .map(|language| &settings[format!("stateLens.{language}")]);
    let selected = if let Some(value) = dotted.filter(|value| value.is_object()) {
        value
    } else {
        selected
    };
    if selected.is_object() {
        selected
    } else {
        settings
    }
}
fn diagnostics_setting(settings: &Value) -> Option<bool> {
    let selected = selected_settings(settings);
    selected["diagnostics"]
        .as_bool()
        .map(|diagnostics| diagnostics && selected["enabled"].as_bool().unwrap_or(true))
}

fn noise_level_setting(settings: &Value) -> Option<NoiseLevel> {
    selected_settings(settings)["noiseLevel"]
        .as_str()
        .and_then(NoiseLevel::parse)
}

fn lens_view_setting(settings: &Value) -> Option<LensView> {
    selected_settings(settings)["lensView"]
        .as_str()
        .and_then(LensView::parse)
}

fn disabled_checks(settings: &Value) -> std::collections::BTreeSet<String> {
    selected_settings(settings)["disabledChecks"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_str().map(String::from))
        .collect()
}
pub fn serve() -> Result<()> {
    let (sender, receiver) = mpsc::channel();
    let incoming = Arc::new(AtomicU64::new(0));
    let generation = incoming.clone();
    thread::spawn(move || {
        let mut input = io::stdin().lock();
        loop {
            match read_message(&mut input) {
                Ok(Some(message)) => {
                    let method = message["method"].as_str().unwrap_or("");
                    if DOCUMENT_CHANGES.contains(&method) {
                        generation.fetch_add(1, Ordering::SeqCst);
                    }
                    if sender.send(Ok(message)).is_err() {
                        break;
                    }
                }
                Ok(None) => break,
                Err(e) => {
                    let _ = sender.send(Err(e));
                    break;
                }
            }
        }
    });
    let mut engine = Engine::new()?;
    let mut open: BTreeMap<String, i64> = BTreeMap::new();
    let mut roots = vec![];
    let mut shutdown = false;
    let mut cancelled = BTreeSet::new();
    let mut queue: VecDeque<PathBuf> = VecDeque::new();
    let mut indexing = false;
    let mut indexed_paths = BTreeSet::new();
    let mut processed = 0;
    let mut publish_diagnostics = true;
    let mut noise_level = NoiseLevel::All;
    let mut lens_view = LensView::All;
    let mut markdown_hover = false;
    let mut progress_enabled = false;
    let mut partial_results = false;
    let mut dirty = false;
    let mut published: BTreeMap<String, Value> = BTreeMap::new();
    loop {
        let message = match receiver.recv_timeout(Duration::from_millis(INDEX_IDLE_MS)) {
            Ok(message) => message?,
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
            Err(mpsc::RecvTimeoutError::Timeout) => {
                if dirty && publish_diagnostics {
                    let before = incoming.load(Ordering::SeqCst);
                    let report = report_for_client(
                        &mut engine,
                        progress_enabled,
                        partial_results,
                        noise_level,
                        lens_view,
                        &incoming,
                        processed,
                    );
                    if before == processed && incoming.load(Ordering::SeqCst) == before {
                        dirty = false;
                        for uri in open.keys() {
                            let Some(params) =
                                diagnostics(&engine, &report, uri, noise_level, lens_view)
                            else {
                                continue;
                            };
                            if published.get(uri) != Some(&params) {
                                send(
                                    json!({"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":params}),
                                )?;
                                published.insert(uri.clone(), params);
                            }
                        }
                    }
                    continue;
                }
                const INDEX_BATCH_SIZE: usize = 8;
                let mut loaded_any = false;
                for _ in 0..INDEX_BATCH_SIZE {
                    let Some(file) = queue.pop_front() else {
                        break;
                    };
                    loaded_any = true;
                    let Ok(url) = Url::from_file_path(&file) else {
                        continue;
                    };
                    let uri = url.to_string();
                    if !open.contains_key(&uri) {
                        if let Err(error) = engine.load_file(&file) {
                            engine.skipped.push(format!("{}: {error}", file.display()));
                        }
                    }
                }
                if !loaded_any && indexing {
                    indexing = false;
                    dirty = true;
                    send(
                        json!({"jsonrpc":"2.0","method":"stateLens/indexing","params":{"remaining":0}}),
                    )?;
                }
                continue;
            }
        };
        let method = message["method"].as_str().unwrap_or("");
        let p = &message["params"];
        let id = message.get("id").cloned();
        if DOCUMENT_CHANGES.contains(&method) {
            processed += 1;
            dirty = true;
        }
        let result: Result<Value> = (|| match method {
            "initialize" => {
                partial_results = p["initializationOptions"]["partialResults"]
                    .as_bool()
                    .unwrap_or(false);
                progress_enabled = p["initializationOptions"]["analysisProgress"]
                    .as_bool()
                    .unwrap_or(false);
                markdown_hover = p["capabilities"]["textDocument"]["hover"]["contentFormat"]
                    .as_array()
                    .is_some_and(|formats| formats.iter().any(|format| format == "markdown"));
                if let Some(folders) = p["workspaceFolders"].as_array() {
                    for folder in folders {
                        if let Some(root) = folder["uri"].as_str().and_then(path) {
                            roots.push(root);
                        }
                    }
                }
                if roots.is_empty() {
                    if let Some(root) = p["rootUri"].as_str().and_then(path) {
                        roots.push(root);
                    }
                }
                engine.set_disabled_checks(disabled_checks(&p["initializationOptions"]));
                publish_diagnostics =
                    diagnostics_setting(&p["initializationOptions"]).unwrap_or(true);
                noise_level =
                    noise_level_setting(&p["initializationOptions"]).unwrap_or(NoiseLevel::All);
                lens_view = lens_view_setting(&p["initializationOptions"]).unwrap_or(LensView::All);
                Ok(
                    json!({"capabilities":{"experimental":{"stateLens":{"analysisProgress":2,"sharedState":1,"divisionAnalysis":1,"stateTraces":2,"conditionContract":1,"stateAnnotations":2,"aliasAnalysis":1,"ruleCatalog":1,"noiseLevel":1,"lensView":1,"languages":crate::analysis::SUPPORTED_LANGUAGES}},"positionEncoding":"utf-16","textDocumentSync":{"openClose":true,"change":2,"save":{"includeText":false}},"hoverProvider":true,"inlayHintProvider":true},"serverInfo":{"name":SOURCE,"version":env!("CARGO_PKG_VERSION")}}),
                )
            }
            "initialized" => {
                for root in &roots {
                    queue.extend(Engine::workspace_files(root)?);
                }
                indexed_paths.extend(queue.iter().cloned());
                indexing = !queue.is_empty();
                Ok(Value::Null)
            }
            "shutdown" => {
                shutdown = true;
                Ok(Value::Null)
            }
            "exit" => Ok(Value::Null),
            "$/cancelRequest" => {
                cancelled.insert(p["id"].to_string());
                Ok(Value::Null)
            }
            "textDocument/didOpen" => {
                let doc = &p["textDocument"];
                let uri = doc["uri"].as_str().context("document URI")?;
                let version = doc["version"].as_i64().context("document version")?;
                engine.set(
                    uri.into(),
                    doc["languageId"].as_str().context("language")?,
                    doc["text"].as_str().context("text")?.into(),
                    Some(version),
                )?;
                open.insert(uri.into(), version);
                Ok(Value::Null)
            }
            "textDocument/didChange" => {
                let uri = p["textDocument"]["uri"].as_str().context("document URI")?;
                let version = p["textDocument"]["version"].as_i64().context("version")?;
                if open.get(uri).is_some_and(|v| *v >= version) {
                    return Ok(Value::Null);
                }
                let mut source = engine.source(uri).context("document not open")?.to_string();
                for change in p["contentChanges"].as_array().context("changes")? {
                    let text = change["text"].as_str().context("text")?;
                    if change.get("range").is_some() {
                        let start = byte_offset(
                            &source,
                            serde_json::from_value(change["range"]["start"].clone())?,
                        )
                        .context("invalid start position")?;
                        let end = byte_offset(
                            &source,
                            serde_json::from_value(change["range"]["end"].clone())?,
                        )
                        .context("invalid end position")?;
                        if start > end {
                            bail!("reversed edit");
                        }
                        source.replace_range(start..end, text);
                    } else {
                        source = text.into();
                    }
                }
                let file = path(uri).context("file URI")?;
                let language = language_name(&file).context("language")?;
                engine.set(uri.into(), language, source, Some(version))?;
                open.insert(uri.into(), version);
                Ok(Value::Null)
            }
            "textDocument/didClose" => {
                let uri = p["textDocument"]["uri"].as_str().context("URI")?;
                open.remove(uri);
                engine.remove(uri);
                if published.remove(uri).is_some() {
                    send(
                        json!({"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{"uri":uri,"diagnostics":[]}}),
                    )?;
                }
                if let Some(file) = path(uri).filter(|p| p.is_file() && indexed_paths.contains(p)) {
                    engine.load_file(&file)?;
                }
                Ok(Value::Null)
            }
            "workspace/didChangeWatchedFiles" => {
                if let Some(changes) = p["changes"].as_array() {
                    for change in changes {
                        let Some(uri) = change["uri"].as_str() else {
                            continue;
                        };
                        if open.contains_key(uri) {
                            continue;
                        }
                        engine.remove(uri);
                        if let Some(file) = path(uri) {
                            if change["type"] == 3 {
                                indexed_paths.remove(&file);
                                queue.retain(|queued| queued != &file);
                            } else {
                                if change["type"] == 1 {
                                    for root in &roots {
                                        if file.starts_with(root) {
                                            indexed_paths.extend(Engine::workspace_files(root)?);
                                        }
                                    }
                                }
                                if file.is_file() && indexed_paths.contains(&file) {
                                    engine.load_file(&file)?;
                                }
                            }
                        }
                    }
                }
                Ok(Value::Null)
            }
            "stateLens/rules" => Ok(crate::catalog::cells(crate::analysis::SUPPORTED_LANGUAGES)),
            "stateLens/ranges" | "textDocument/hover" | "textDocument/inlayHint" => {
                let before = incoming.load(Ordering::SeqCst);
                let report = report_for_client(
                    &mut engine,
                    progress_enabled,
                    partial_results,
                    noise_level,
                    lens_view,
                    &incoming,
                    processed,
                );
                if incoming.load(Ordering::SeqCst) != before || before != processed {
                    bail!(SUPERSEDED);
                }
                let uri = p["textDocument"]["uri"].as_str().context("URI")?;
                if method == "textDocument/inlayHint" {
                    let source = engine.source(uri).context("source unavailable")?;
                    let start = serde_json::from_value(p["range"]["start"].clone())?;
                    let end = serde_json::from_value(p["range"]["end"].clone())?;
                    return Ok(inlay_hints(
                        &report,
                        source,
                        uri,
                        start,
                        end,
                        noise_level,
                        lens_view,
                    ));
                }
                let document = report
                    .documents
                    .iter()
                    .find(|d| d.uri == uri)
                    .context("document unavailable")?;
                let source = engine.source(uri).context("source unavailable")?;
                if method == "textDocument/hover" {
                    let offset =
                        byte_offset(source, serde_json::from_value(p["position"].clone())?)
                            .context("position")?;
                    let matches: Vec<_> = document
                        .findings
                        .iter()
                        .filter(|f| {
                            noise_level.includes(f.tier)
                                && lens_view.includes_family(&f.family)
                                && f.trigger.start <= offset
                                && offset < f.trigger.end
                        })
                        .map(|f| hover_description(f, markdown_hover))
                        .collect();
                    if matches.is_empty() {
                        Ok(Value::Null)
                    } else {
                        Ok(
                            json!({"contents":{"kind":if markdown_hover {"markdown"} else {"plaintext"},"value":matches.join("\n\n")}}),
                        )
                    }
                } else {
                    let mut snapshot =
                        ranges(document, source, report.generation, noise_level, lens_view);
                    snapshot["indexing"] = json!(indexing);
                    snapshot["limitations"] = json!(report.limitations);
                    Ok(snapshot)
                }
            }
            "workspace/didChangeConfiguration" => {
                engine.set_disabled_checks(disabled_checks(&p["settings"]));
                if let Some(level) = noise_level_setting(&p["settings"]) {
                    noise_level = level;
                }
                if let Some(view) = lens_view_setting(&p["settings"]) {
                    lens_view = view;
                }
                dirty = true;
                if let Some(enabled) = diagnostics_setting(&p["settings"]) {
                    publish_diagnostics = enabled;
                    dirty = enabled;
                    if !enabled {
                        for uri in std::mem::take(&mut published).into_keys() {
                            send(
                                json!({"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{"uri":uri,"diagnostics":[]}}),
                            )?;
                        }
                    }
                }
                Ok(Value::Null)
            }
            "textDocument/didSave" | "$/setTrace" => Ok(Value::Null),
            _ => bail!("unsupported method: {method}"),
        })();
        if let Some(id) = id {
            let response = if cancelled.remove(&id.to_string()) {
                json!({"jsonrpc":"2.0","id":id,"error":{"code":-32800,"message":"Request cancelled"}})
            } else {
                match result {
                    Ok(value) => json!({"jsonrpc":"2.0","id":id,"result":value}),
                    Err(error) => {
                        let message = error.to_string();
                        let code = if message == SUPERSEDED {
                            CONTENT_MODIFIED
                        } else {
                            INTERNAL_ERROR
                        };
                        json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":message}})
                    }
                }
            };
            send(response)?;
        } else if let Err(error) = result {
            send(
                json!({"jsonrpc":"2.0","method":"window/logMessage","params":{"type":1,"message":error.to_string()}}),
            )?;
        }
        if method == "exit" {
            if !shutdown {
                bail!("exit before shutdown");
            }
            break;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mutex_diagnostics_warn_only_on_direct_violation_witnesses() {
        let mut engine = Engine::new().unwrap();
        engine.set("file:///locks.py".into(), "python", "import threading\nm = threading.Lock()\ndef f():\n    m.acquire()\n    m.acquire()\ndef caller():\n    f()\n".into(), Some(1)).unwrap();
        let report = engine.analyze();
        let findings = &report.documents[0].findings;
        assert!(findings
            .iter()
            .any(|f| f.defect == crate::mutex::DEFECT && warning(f)));
        for finding in findings.iter().filter(|f| {
            f.defect == crate::mutex::DEFECT
                && (f.origin == "propagated"
                    || f.mechanism.as_deref() == Some(crate::mutex::CRITICAL_SECTION))
        }) {
            assert!(!warning(finding));
        }
    }

    #[test]
    fn guide_urls_follow_taxonomy_routes() {
        for (family, defect) in [
            ("mutated-state", "var-let-mut"),
            ("mutated-state", "impure-functions"),
            ("unstructured-state", "type-errors"),
            ("shared-state", "threading-mutexes"),
        ] {
            assert_eq!(
                defect_guide_url(family, defect),
                format!("https://badsoftware.untra.io/en/{family}/{defect}/")
            );
        }
    }

    #[test]
    fn hover_markdown_escapes_explanation_without_escaping_the_link() {
        let mut engine = Engine::new().unwrap();
        engine
            .set(
                "file:///clock.ts".into(),
                "typescript",
                "function clock(){return Date.now();}".into(),
                Some(1),
            )
            .unwrap();
        let mut finding = engine.analyze().documents.remove(0).findings.remove(0);
        finding.explanation = "[Open](command:unexpected) <b>text</b> *emphasis*".into();
        let hover = hover_description(&finding, true);
        assert!(hover.contains(r"\[Open\]\(command\:unexpected\) \<b\>text\<\/b\> \*emphasis\*"));
        assert!(hover.contains(
            "[Guide](<https://badsoftware.untra.io/en/mutated-state/time-money-entropy/>)"
        ));
        assert!(hover_description(&finding, false).contains(&finding.explanation));
    }
}
