use crate::fact_index::{owner_index, walk_iterative, FactIndex};
use crate::model::*;
use anyhow::{bail, Context, Result};
use std::sync::{Arc, OnceLock};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap, HashSet},
    path::{Path, PathBuf},
};
use tree_sitter::{
    InputEdit, Language, Node, Parser, Point, Query, QueryCursor, StreamingIterator, Tree,
};
use url::Url;
struct RuleMetadataIndex {
    cwes_by_id: HashMap<String, Vec<String>>,
    family_by_defect: HashMap<String, String>,
}
fn rule_metadata_index() -> &'static RuleMetadataIndex {
    static INDEX: OnceLock<RuleMetadataIndex> = OnceLock::new();
    INDEX.get_or_init(|| {
        let value: serde_json::Value =
            serde_json::from_str(include_str!(concat!(env!("OUT_DIR"), "/rules.json")))
                .expect("rule metadata");
        let mut cwes_by_id = HashMap::new();
        let mut family_by_defect = HashMap::new();
        if let Some(rules) = value["rules"].as_array() {
            for r in rules {
                if let (Some(defect), Some(family)) = (r["defect"].as_str(), r["family"].as_str()) {
                    family_by_defect
                        .entry(defect.to_owned())
                        .or_insert_with(|| family.to_owned());
                }
                if let Some(id) = r["id"].as_str() {
                    let cwes = r["related_cwes"]
                        .as_array()
                        .map(|values| {
                            values
                                .iter()
                                .filter_map(|v| v.as_str().map(str::to_owned))
                                .collect()
                        })
                        .unwrap_or_default();
                    cwes_by_id.insert(id.to_owned(), cwes);
                }
            }
        }
        RuleMetadataIndex {
            cwes_by_id,
            family_by_defect,
        }
    })
}
pub(crate) fn related_cwes(rule_id: &str) -> Vec<String> {
    rule_metadata_index()
        .cwes_by_id
        .get(rule_id)
        .cloned()
        .unwrap_or_default()
}
fn rule_family(defect: &str) -> &'static str {
    rule_metadata_index()
        .family_by_defect
        .get(defect)
        .map(String::as_str)
        .unwrap_or("mutated-state")
}
include!(concat!(env!("OUT_DIR"), "/queries.rs"));

type ProjectCheck =
    fn(&[crate::project::Source<'_>], Option<std::time::Instant>) -> Vec<(usize, Finding)>;
pub type ProgressCallback<'a> = dyn FnMut(&str, i64, usize, usize, &str, &[&str]) + 'a;
type CheckpointCallback<'a> = dyn FnMut(&DocumentReport, &str) + 'a;

const MAX_FILE_BYTES: u64 = 2 * 1024 * 1024;
const EXCLUDED: &[&str] = &["node_modules", "target", "vendor", "dist", "build", ".git"];
const MUTATING_METHODS: &[&str] = &[
    "sort",
    "sort_unstable",
    "reverse",
    "push",
    "pop",
    "splice",
    "shift",
    "unshift",
    "set",
    "insert",
    "remove",
    "clear",
    "append",
    "truncate",
    "retain",
    "borrow_mut",
    "fetch_add",
    "fetch_sub",
    "store",
];

pub fn language_name(path: &Path) -> Option<&'static str> {
    match path.extension()?.to_str()? {
        #[cfg(feature = "go")]
        "go" => Some("go"),
        #[cfg(feature = "rust")]
        "rs" => Some("rust"),
        #[cfg(feature = "typescript")]
        "ts" => Some("typescript"),
        #[cfg(feature = "javascript")]
        "js" | "mjs" | "cjs" => Some("javascript"),
        #[cfg(feature = "python")]
        "py" => Some("python"),
        _ => None,
    }
}
pub(crate) fn grammar(name: &str) -> Result<Language> {
    Ok(match name {
        #[cfg(feature = "go")]
        "go" => tree_sitter_go::LANGUAGE.into(),
        #[cfg(feature = "python")]
        "python" => tree_sitter_python::LANGUAGE.into(),
        #[cfg(feature = "rust")]
        "rust" => tree_sitter_rust::LANGUAGE.into(),
        #[cfg(feature = "javascript")]
        "javascript" => tree_sitter_javascript::LANGUAGE.into(),
        #[cfg(feature = "typescript")]
        "typescript" => tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
        _ => bail!("unsupported language: {name}"),
    })
}
fn text<'a>(node: Node<'_>, source: &'a str) -> &'a str {
    &source[node.byte_range()]
}
fn nodes(node: Node<'_>) -> Vec<Node<'_>> {
    walk_iterative(node)
}
fn point(source: &str, offset: usize) -> Point {
    let prefix = &source[..offset];
    Point::new(
        prefix.bytes().filter(|b| *b == b'\n').count(),
        prefix.rfind('\n').map_or(offset, |i| offset - i - 1),
    )
}
fn scope(node: Node<'_>, root: Span) -> Span {
    let mut ancestor = Some(node);
    let mut python = false;
    while let Some(n) = ancestor {
        python |= n.kind() == "module";
        ancestor = n.parent();
    }
    let mut current = node.parent();
    while let Some(n) = current {
        if python {
            if matches!(
                n.kind(),
                "function_definition" | "lambda" | "class_definition"
            ) {
                return Span::of(n);
            }
            current = n.parent();
            continue;
        }
        if matches!(
            n.kind(),
            "statement_block"
                | "block"
                | "for_statement"
                | "for_expression"
                | "function_definition"
                | "lambda"
                | "function_declaration"
                | "function_item"
                | "method_declaration"
                | "method_definition"
                | "arrow_function"
                | "function_expression"
                | "func_literal"
                | "closure_expression"
        ) {
            return Span::of(n);
        }
        current = n.parent();
    }
    root
}
fn owner(functions: &[Function], span: Span) -> Option<usize> {
    owner_index(functions, span)
}

#[derive(Clone)]
struct Binding {
    name: String,
    range: Span,
    scope: Span,
    function: Option<usize>,
    parameter: Option<usize>,
    mutable: bool,
    type_name: String,
    language: String,
    alias: Option<String>,
    fresh: bool,
    callable: Option<Span>,
}
#[derive(Clone)]
struct Call {
    range: Span,
    owner: Option<usize>,
    name: String,
    arguments: Vec<String>,
}
#[derive(Clone)]
struct Import {
    local: String,
    symbol: Option<String>,
    module: String,
}
struct Parsed {
    tree: Tree,
    source: String,
    language: String,
    version: Option<i64>,
}
#[derive(Clone)]
struct Facts {
    recursion_sites: Vec<Span>,
    recursion_callables: Vec<Span>,
    resource_sites: Vec<Span>,
    report: DocumentReport,
    bindings: Vec<Binding>,
    bindings_by_name: HashMap<String, Vec<usize>>,
    calls: Vec<Call>,
    imports: Vec<Import>,
    source: String,
    resolvable: Vec<bool>,
    fact_index: FactIndex,
    base_graph: Option<crate::state::StateGraph>,
    seen_findings: HashSet<(Span, String, String)>,
    seen_unresolved: HashSet<(Span, String)>,
}
fn resolve_binding_indexed<'a>(
    bindings: &'a [Binding],
    by_name: &HashMap<String, Vec<usize>>,
    name: &str,
    at: Span,
) -> Option<&'a Binding> {
    let indices = by_name.get(name)?;
    indices
        .iter()
        .map(|&i| &bindings[i])
        .filter(|b| {
            b.scope.contains(at)
                && (b.parameter.is_some()
                    || b.function.is_none()
                    || matches!(b.language.as_str(), "typescript" | "javascript")
                    || b.language == "python"
                    || b.range.start <= at.start)
        })
        .min_by_key(|b| (b.scope.len(), usize::MAX - b.range.start))
}

impl Facts {
    fn push_binding(&mut self, binding: Binding) {
        let idx = self.bindings.len();
        self.bindings_by_name
            .entry(binding.name.clone())
            .or_default()
            .push(idx);
        self.bindings.push(binding);
    }
    fn resolve_binding(&self, name: &str, at: Span) -> Option<&Binding> {
        resolve_binding_indexed(&self.bindings, &self.bindings_by_name, name, at)
    }
}

pub struct Engine {
    parsed: BTreeMap<String, Parsed>,
    queries: BTreeMap<String, Vec<(String, Query)>>,
    cache: BTreeMap<String, Facts>,
    pub generation: u64,
    pub skipped: Vec<String>,
    disabled_checks: BTreeSet<String>,
    memo: Option<(u64, usize, Option<std::time::Duration>, Arc<Report>)>,
}
impl Engine {
    pub fn new() -> Result<Self> {
        let mut queries: BTreeMap<String, Vec<(String, Query)>> = BTreeMap::new();
        for &(path, source) in QUERIES {
            let language = path.split('/').next().unwrap();
            let query =
                Query::new(&grammar(language)?, source).with_context(|| format!("query {path}"))?;
            queries
                .entry(language.into())
                .or_default()
                .push((path.into(), query));
        }
        Ok(Self {
            parsed: BTreeMap::new(),
            queries,
            cache: BTreeMap::new(),
            generation: 0,
            skipped: vec![],
            disabled_checks: BTreeSet::new(),
            memo: None,
        })
    }
    pub fn set(
        &mut self,
        uri: String,
        language: &str,
        source: String,
        version: Option<i64>,
    ) -> Result<()> {
        if source.len() as u64 > MAX_FILE_BYTES {
            bail!("document exceeds {MAX_FILE_BYTES} bytes");
        }
        let mut parser = Parser::new();
        parser.set_language(&grammar(language)?)?;
        let previous = self.parsed.get(&uri).filter(|p| p.language == language);
        let edited = previous.map(|old| {
            let mut tree = old.tree.clone();
            let mut start = old
                .source
                .bytes()
                .zip(source.bytes())
                .take_while(|(a, b)| a == b)
                .count();
            while !old.source.is_char_boundary(start) || !source.is_char_boundary(start) {
                start -= 1;
            }
            let mut suffix = old.source[start..]
                .bytes()
                .rev()
                .zip(source[start..].bytes().rev())
                .take_while(|(a, b)| a == b)
                .count();
            while !old.source.is_char_boundary(old.source.len() - suffix)
                || !source.is_char_boundary(source.len() - suffix)
            {
                suffix -= 1;
            }
            let old_end = old.source.len() - suffix;
            let new_end = source.len() - suffix;
            tree.edit(&InputEdit {
                start_byte: start,
                old_end_byte: old_end,
                new_end_byte: new_end,
                start_position: point(&old.source, start),
                old_end_position: point(&old.source, old_end),
                new_end_position: point(&source, new_end),
            });
            tree
        });
        let tree = parser
            .parse(&source, edited.as_ref())
            .context("parse cancelled")?;
        self.cache.remove(&uri);
        self.parsed.insert(
            uri,
            Parsed {
                tree,
                source,
                language: language.into(),
                version,
            },
        );
        self.generation += 1;
        Ok(())
    }
    pub fn remove(&mut self, uri: &str) {
        self.parsed.remove(uri);
        self.cache.remove(uri);
        self.generation += 1;
    }
    pub fn source(&self, uri: &str) -> Option<&str> {
        self.parsed.get(uri).map(|p| p.source.as_str())
    }
    pub fn workspace_files(path: &Path) -> Result<Vec<PathBuf>> {
        let root = path.canonicalize()?;
        let mut files = Vec::new();
        for entry in ignore::WalkBuilder::new(root)
            .hidden(true)
            .filter_entry(|e| !EXCLUDED.contains(&e.file_name().to_str().unwrap_or("")))
            .build()
        {
            let entry = entry?;
            if entry.file_type().is_some_and(|t| t.is_file())
                && language_name(entry.path()).is_some()
            {
                files.push(entry.into_path());
            }
        }
        files.sort();
        Ok(files)
    }
    pub fn load(&mut self, path: &Path) -> Result<()> {
        let absolute = path.canonicalize()?;
        if absolute.is_file() {
            return self.load_file(&absolute);
        }
        for entry in ignore::WalkBuilder::new(&absolute)
            .hidden(true)
            .filter_entry(|e| !EXCLUDED.contains(&e.file_name().to_str().unwrap_or("")))
            .build()
        {
            match entry {
                Ok(e)
                    if e.file_type().is_some_and(|t| t.is_file())
                        && language_name(e.path()).is_some() =>
                {
                    if let Err(error) = self.load_file(e.path()) {
                        self.skipped
                            .push(format!("{}: {error}", e.path().display()));
                    }
                }
                Err(error) => self.skipped.push(error.to_string()),
                _ => {}
            }
        }
        Ok(())
    }
    pub fn load_file(&mut self, path: &Path) -> Result<()> {
        let language = language_name(path).context("unsupported file extension")?;
        if path.metadata()?.len() > MAX_FILE_BYTES {
            bail!("file exceeds size limit");
        }
        let source = std::fs::read_to_string(path)?;
        if source
            .lines()
            .take(8)
            .any(|l| l.contains("Code generated") && l.contains("DO NOT EDIT"))
        {
            return Ok(());
        }
        let uri = Url::from_file_path(path)
            .map_err(|_| anyhow::anyhow!("invalid file path"))?
            .to_string();
        self.set(uri, language, source, None)
    }
    pub fn set_disabled_checks(&mut self, checks: BTreeSet<String>) {
        if self.disabled_checks != checks {
            self.disabled_checks = checks;
            self.generation += 1;
            self.memo = None;
        }
    }
    pub fn analyze(&mut self) -> Report {
        (*self.report()).clone()
    }
    pub fn report(&mut self) -> Arc<Report> {
        self.report_with_progress(&mut |_, _, _, _, _, _| {})
    }
    pub fn report_with_progress(&mut self, progress: &mut ProgressCallback<'_>) -> Arc<Report> {
        self.report_with_batches(progress, None, None)
    }
    pub(crate) fn report_with_batches(
        &mut self,
        progress: &mut ProgressCallback<'_>,
        checkpoint: Option<&mut CheckpointCallback<'_>>,
        budget: Option<std::time::Duration>,
    ) -> Arc<Report> {
        if let Some((generation, skipped, cached_budget, report)) = &self.memo {
            if *generation == self.generation
                && *skipped == self.skipped.len()
                && *cached_budget == budget
            {
                return report.clone();
            }
        }
        let report = Arc::new(self.compute(progress, checkpoint, budget));
        self.memo = Some((self.generation, self.skipped.len(), budget, report.clone()));
        report
    }
    fn compute(
        &mut self,
        progress: &mut ProgressCallback<'_>,
        mut checkpoint: Option<&mut CheckpointCallback<'_>>,
        budget: Option<std::time::Duration>,
    ) -> Report {
        let enabled_finding = |finding: &Finding| {
            !self.disabled_checks.contains(&finding.defect)
                && finding.compound.as_ref().is_none_or(|c| {
                    c.ingredients.iter().all(|e| {
                        !self
                            .disabled_checks
                            .contains(e.rule_id.rsplit('.').next().unwrap_or_default())
                    })
                })
        };
        let mut totals = BTreeMap::new();
        let mut inputs: Vec<_> = self.parsed.iter().collect();
        if checkpoint.is_some() {
            inputs.sort_by_key(|(_, parsed)| parsed.version.is_none());
        }
        for (uri, p) in inputs {
            let queries = &self.queries[&p.language];
            let fresh = !self.cache.contains_key(uri);
            let enabled = |name: &str| !self.disabled_checks.contains(name);
            let steps: Vec<&str> = if fresh {
                queries
                    .iter()
                    .filter_map(|(path, _)| query_rule(path))
                    .filter(|name| enabled(name))
                    .chain([LOCAL_SEMANTIC_STEP, CROSS_FILE_STEP])
                    .collect()
            } else {
                vec![CROSS_FILE_STEP]
            };
            let total = steps.len();
            let mut completed = 0;
            if fresh {
                let facts = extract(uri, p, queries, &mut |rule| {
                    if enabled(rule) {
                        if let Some(version) = p.version {
                            progress(
                                uri,
                                version,
                                completed,
                                total,
                                rule,
                                if completed == 0 { &steps } else { &[] },
                            );
                        }
                        completed += 1;
                    }
                });
                self.cache.insert(uri.clone(), facts);
            }
            if let Some(version) = p.version {
                if let Some(emit) = checkpoint.as_mut() {
                    let cached = &self.cache[uri];
                    let mut local = cached.report.clone();
                    local.findings.retain(enabled_finding);
                    crate::annotations::build_annotations(
                        &walk_iterative(p.tree.root_node()),
                        &cached.fact_index,
                        &p.source,
                        &mut local,
                    );
                    emit(&local, &p.source);
                }
                progress(
                    uri,
                    version,
                    completed,
                    total,
                    CROSS_FILE_STEP,
                    if completed == 0 { &steps } else { &[] },
                );
                totals.insert(uri.clone(), (version, total));
            }
        }
        let mut facts: Vec<_> = self.cache.values().cloned().collect();
        for f in &mut facts {
            f.report.findings.retain(enabled_finding);
        }
        let mut skipped_batches = Vec::new();
        let deadline = || budget.map(|duration| std::time::Instant::now() + duration);
        if !propagate(&mut facts, deadline()) {
            skipped_batches.push("Cross-file call propagation");
        }
        let project_checks: [(&str, ProjectCheck); 4] = [
            (crate::recursion::DEFECT, crate::recursion::analyze),
            (
                crate::resource_leaks::DEFECT,
                crate::resource_leaks::analyze,
            ),
            (crate::hermetic::DEFECT, crate::hermetic::analyze),
            (crate::volatile::DEFECT, crate::volatile::analyze),
        ];
        for (defect, check) in project_checks {
            if self.disabled_checks.contains(defect) {
                continue;
            }
            let check_deadline = deadline();
            let found = {
                let sources: Vec<_> = facts
                    .iter()
                    .map(|f| crate::project::Source {
                        uri: &f.report.uri,
                        recursion_sites: &f.recursion_sites,
                        recursion_callables: &f.recursion_callables,
                        resource_sites: &f.resource_sites,
                        path: uri_path(&f.report.uri),
                        language: &f.report.language,
                        text: &f.source,
                        root: self.parsed[&f.report.uri].tree.root_node(),
                        functions: f.report.functions.iter().map(|x| x.range).collect(),
                    })
                    .collect();
                check(&sources, check_deadline)
            };
            if check_deadline.is_some_and(|end| std::time::Instant::now() >= end) {
                skipped_batches.push(defect);
                continue;
            }
            for (document, finding) in found {
                facts[document].report.findings.push(finding);
            }
        }
        let mut documents = facts
            .iter()
            .map(|f| crate::state::DocumentIdentity {
                id: f.report.uri.clone(),
                uri: f.report.uri.clone(),
                source_hash: crate::model::hash(&f.source),
                byte_length: f.source.len(),
                version: self.parsed[&f.report.uri].version,
            })
            .collect::<Vec<_>>();
        documents.sort_by(|a, b| a.id.cmp(&b.id));
        let snapshot_id = crate::model::hash(
            &serde_json::to_string(
                &serde_json::to_value((self.generation, &documents)).expect("snapshot value"),
            )
            .expect("snapshot serialization"),
        );
        let report = Report { schema_version: SCHEMA_VERSION, generation: self.generation, documents: facts.into_iter().map(|mut f| {
            for function in &mut f.report.functions {
                function.effects = f.report.findings.iter().filter(|x| x.function == Some(function.range)).map(|x| x.effect.clone()).collect::<BTreeSet<_>>().into_iter().collect();
            }
            f.report.findings.sort_by_key(|x| (x.trigger.start,x.rule_id.clone(),x.origin.clone()));
            let parsed = &self.parsed[&f.report.uri];
            crate::unstructured::returned_bindings(parsed.tree.root_node(), &f.source, &mut f.report, |name, at| resolve_binding_indexed(&f.bindings, &f.bindings_by_name, name, at).map(|b| b.range));
            let imports: Vec<_> = f.imports.iter().map(|i| (i.local.clone(), i.module.clone(), i.symbol.clone())).collect();
            crate::annotations::analyze(parsed.tree.root_node(), &f.source, &mut f.report, &imports, |name, at| resolve_binding_indexed(&f.bindings, &f.bindings_by_name, name, at).is_some());
            crate::replay::detect(parsed.tree.root_node(), &f.source, &mut f.report);
            f.report.findings.retain(enabled_finding);
            crate::annotations::resolve_regions(parsed.tree.root_node(), &mut f.report);
            let mut graph = f.base_graph.take().unwrap_or_else(|| {
                crate::state::extract_for(&f.report.language, parsed.tree.root_node(), &f.report.uri, &f.source, |name, at| resolve_binding_indexed(&f.bindings, &f.bindings_by_name, name, at).map(|b| b.range))
            });
            graph.qualify_snapshot(self.generation, documents.clone(), snapshot_id.clone());
            crate::unstructured::qualify(&mut f.report, &mut graph);
            graph.explain(&mut f.report);
            if !self.disabled_checks.contains(crate::aliasing::DEFECT) {
                crate::aliasing::detect(&mut graph, &mut f.report);
                f.report.findings.sort_by_key(|x| (x.trigger.start, x.rule_id.clone(), x.origin.clone()));
            }
            f.report.state_graph = Some(graph);
            let compound_complete = crate::compounds::analyze(&mut f.report, deadline());
            for finding in &mut f.report.findings {
                let classified = crate::rules::classify_tier(finding);
                if classified > finding.tier {
                    finding.tier = classified;
                }
            }
            for batch in skipped_batches.iter().copied().chain((!compound_complete).then_some("Compound overlap checks")) {
                f.report.unresolved.push(Unresolved { range: Span { start: 0, end: 0 }, reason: format!("{batch} timed out; completed findings are available.") });
            }
            crate::annotations::build_annotations(&walk_iterative(parsed.tree.root_node()), &f.fact_index, &f.source, &mut f.report);
            f.report
        }).collect(), limitations: std::iter::once("Susceptibility is not a bug diagnosis. Dynamic dispatch, general alias escape, macro expansion, type inference and domain invariants are not resolved.".into()).chain(self.skipped.clone()).collect() };
        for (uri, (version, total)) in totals {
            progress(&uri, version, total, total, FINALIZING_STEP, &[]);
        }
        report
    }
}

fn base_name(expression: &str) -> &str {
    expression
        .trim()
        .trim_start_matches('&')
        .trim_start_matches("mut ")
        .trim_start_matches('*')
        .split(['.', '[', '('])
        .next()
        .unwrap_or("")
        .trim()
}
fn mutation(facts: &Facts, target: &str, at: Span, indirect: bool) -> Effect {
    let name = base_name(target);
    if name == "this" || name == "self" {
        return Effect::ReceiverMutation;
    }
    let Some(b) = facts.resolve_binding(name, at) else {
        return Effect::StructuralSignal;
    };
    if b.function.is_some() && b.function != owner(&facts.report.functions, at) {
        return Effect::GlobalMutation;
    }
    if indirect {
        if let Some(index) = b.parameter {
            let ty = b.type_name.replace(' ', "");
            if b.language == "rust"
                && !ty.contains("&mut")
                && !ty.contains("Cell<")
                && !ty.contains("Atomic")
            {
                return Effect::LocalMutation;
            }
            if b.language == "go"
                && !(ty.starts_with('*') || ty.starts_with("[]") || ty.starts_with("map["))
            {
                return Effect::StructuralSignal;
            }
            return Effect::ArgumentMutation(index);
        }
        if let Some(alias) = &b.alias {
            if alias != name {
                if let Some(original) = facts.resolve_binding(alias, b.range) {
                    if let Some(index) = original.parameter {
                        return Effect::ArgumentMutation(index);
                    }
                    if original.function.is_none() {
                        return Effect::GlobalMutation;
                    }
                }
            }
        }
    }
    if b.function.is_none() || b.function != owner(&facts.report.functions, at) {
        Effect::GlobalMutation
    } else {
        Effect::LocalMutation
    }
}
fn add(
    facts: &mut Facts,
    node: Node<'_>,
    defect: &str,
    effect: Effect,
    explanation: &str,
    resolution: &str,
) {
    let trigger = Span::of(node);
    let family = rule_family(defect);
    let rule_id = format!("{}.{}.{}", facts.report.language, family, defect);
    if !facts
        .seen_findings
        .insert((trigger, rule_id.clone(), format!("{effect:?}")))
    {
        return;
    }
    if (matches!(resolution, "candidate")
        || effect == Effect::StructuralSignal && resolution == "binding-analysis")
        && facts.seen_unresolved.insert((trigger, explanation.into()))
    {
        facts.report.unresolved.push(Unresolved {
            range: trigger,
            reason: explanation.into(),
        });
    }
    let mut finding = Finding {
        tier: SignalTier::LocalSignal,
        assessment: FindingAssessment::Usage,
        shared_state: None,
        state_trace: None,
        division_risk: None,
        rule_id: rule_id.clone(),
        family: family.into(),
        compound: None,
        blast_radius: vec![],
        mechanism: None,
        defect: defect.into(),
        trigger,
        function: owner(&facts.report.functions, trigger).map(|i| facts.report.functions[i].range),
        effect,
        origin: "direct".into(),
        resolution: resolution.into(),
        explanation: explanation.into(),
        related_cwes: related_cwes(&rule_id),
        evidence: vec![Evidence {
            uri: facts.report.uri.clone(),
            range: trigger,
            rule_id,
        }],
        call_path: vec![],
    };
    finding.tier = crate::rules::classify_tier(&finding);
    facts.report.findings.push(finding);
}

const BENIGN_RUST_STDLIB_MACROS: &[&str] = &[
    "matches",
    "format",
    "format_args",
    "write",
    "writeln",
    "concat",
    "stringify",
    "print",
    "println",
    "eprint",
    "eprintln",
    "dbg",
    "assert",
    "assert_eq",
    "assert_ne",
    "debug_assert",
    "debug_assert_eq",
    "debug_assert_ne",
    "panic",
    "todo",
    "unimplemented",
    "unreachable",
    "compile_error",
    "cfg",
    "env",
    "option_env",
    "include",
    "include_str",
    "include_bytes",
    "file",
    "line",
    "column",
    "module_path",
    "concat_bytes",
    "vec",
];

fn is_benign_rust_stdlib_macro(node: Node<'_>, source: &str) -> bool {
    if node.kind() != "macro_invocation" {
        return false;
    }
    let Some(macro_node) = node.child_by_field_name("macro") else {
        return false;
    };
    let raw = text(macro_node, source).trim();
    let trimmed = raw.strip_prefix("::").unwrap_or(raw);
    let mut parts = trimmed.split("::").map(str::trim);
    let Some(first) = parts.next() else {
        return false;
    };
    let name = match parts.last() {
        Some(last) => {
            if !matches!(first, "std" | "core" | "alloc") {
                return false;
            }
            last
        }
        None => first,
    };
    if !BENIGN_RUST_STDLIB_MACROS.contains(&name) {
        return false;
    }
    if name == "vec" {
        let mut cursor = node.walk();
        let has_repeat_semicolon = node
            .children(&mut cursor)
            .find(|child| child.kind() == "token_tree")
            .is_some_and(|tree| {
                let mut tree_cursor = tree.walk();
                let found = tree
                    .children(&mut tree_cursor)
                    .any(|token| token.kind() == ";");
                found
            });
        if has_repeat_semicolon {
            return false;
        }
    }
    true
}

const LOCAL_SEMANTIC_STEP: &str = "Local semantic checks";
const CROSS_FILE_STEP: &str = "Cross-file and compound checks";
const FINALIZING_STEP: &str = "Finalizing";

fn query_rule(path: &str) -> Option<&str> {
    path.split('/').nth(2)
}

fn extract(
    uri: &str,
    parsed: &Parsed,
    queries: &[(String, Query)],
    on_check: &mut dyn FnMut(&str),
) -> Facts {
    let source = &parsed.source;
    let root = parsed.tree.root_node();
    let fact_index = FactIndex::build(root);
    let all = nodes(root);
    let mut captures = vec![];
    for (path, query) in queries {
        if let Some(rule) = query_rule(path) {
            on_check(rule);
            if let Some(spec) = crate::rules::rule_spec(rule) {
                if !spec.has_candidates(&fact_index) {
                    continue;
                }
            }
        }
        let mut cursor = QueryCursor::new();
        let mut matches = cursor.matches(query, root, source.as_bytes());
        while let Some(m) = matches.next() {
            for c in m.captures {
                captures.push((
                    path.as_str(),
                    query.capture_names()[c.index as usize],
                    c.node,
                ));
            }
        }
    }
    on_check(LOCAL_SEMANTIC_STEP);
    let mut functions = vec![];
    for (_, capture, node) in &captures {
        if *capture != "scope" {
            continue;
        }
        let name = node
            .child_by_field_name("name")
            .or_else(|| {
                node.parent()
                    .filter(|p| p.kind() == "variable_declarator")
                    .and_then(|p| p.child_by_field_name("name"))
            })
            .map(|n| text(n, source).to_string())
            .unwrap_or_else(|| format!("<closure@{}>", node.start_byte()));
        let body = node
            .child_by_field_name("body")
            .map(Span::of)
            .unwrap_or(Span::of(*node));
        functions.push(Function {
            name,
            range: Span::of(*node),
            body,
            parameters: vec![],
            effects: vec![],
        });
    }
    functions.sort_by_key(|f| f.range.start);
    functions.dedup_by_key(|f| f.range);
    let mut facts = Facts {
        recursion_callables: captures
            .iter()
            .filter(|(_, name, node)| *name == "recursive_callable" && !node.has_error())
            .map(|(_, _, node)| Span::of(*node))
            .collect(),
        recursion_sites: captures
            .iter()
            .filter(|(_, name, node)| *name == "recursive_call" && !node.has_error())
            .map(|(_, _, node)| Span::of(*node))
            .collect(),
        resource_sites: captures
            .iter()
            .filter(|(_, name, node)| name.starts_with("resource_") && !node.has_error())
            .map(|(_, _, node)| Span::of(*node))
            .collect(),
        report: DocumentReport {
            state_graph: None,
            annotations: vec![],
            uri: uri.into(),
            language: parsed.language.clone(),
            source_hash: hash(source),
            version: parsed.version,
            functions,
            findings: vec![],
            unresolved: vec![],
            parse_errors: root.has_error(),
        },
        bindings: vec![],
        bindings_by_name: HashMap::new(),
        calls: vec![],
        imports: vec![],
        source: source.clone(),
        resolvable: vec![],
        fact_index,
        base_graph: None,
        seen_findings: HashSet::new(),
        seen_unresolved: HashSet::new(),
    };
    let mut function_nodes: HashMap<Span, Node<'_>> = HashMap::new();
    for &n in &all {
        if n.child_by_field_name("body").is_some() {
            function_nodes.entry(Span::of(n)).or_insert(n);
        }
    }
    for function in &facts.report.functions {
        let resolvable = function_nodes.get(&function.range).is_some_and(|node| {
            !(matches!(node.kind(), "method_declaration" | "method_definition")
                || (node.kind() == "function_item"
                    && node
                        .parent()
                        .is_some_and(|p| p.kind() == "declaration_list")))
        });
        facts.resolvable.push(resolvable);
    }
    if matches!(parsed.language.as_str(), "python" | "javascript") {
        let mut param_bindings = Vec::new();
        for (index, function) in facts.report.functions.iter_mut().enumerate() {
            let Some(&node) = function_nodes.get(&function.range) else {
                continue;
            };
            if let Some(parameters) = node
                .child_by_field_name("parameters")
                .or_else(|| node.child_by_field_name("parameter"))
            {
                let mut cursor = parameters.walk();
                let parameters: Vec<_> = if parameters.kind() == "identifier" {
                    vec![parameters]
                } else {
                    parameters.named_children(&mut cursor).collect()
                };
                for parameter in parameters {
                    let name = if matches!(parameter.kind(), "identifier" | "undefined") {
                        Some(parameter)
                    } else {
                        parameter
                            .child_by_field_name("name")
                            .or_else(|| parameter.child_by_field_name("left"))
                            .or_else(|| {
                                parameter
                                    .named_child(0)
                                    .filter(|n| n.kind() == "identifier")
                            })
                    };
                    if let Some(name) = name {
                        let value = text(name, source).to_string();
                        param_bindings.push(Binding {
                            name: value.clone(),
                            range: Span::of(name),
                            scope: function.range,
                            function: Some(index),
                            parameter: Some(function.parameters.len()),
                            mutable: true,
                            type_name: String::new(),
                            language: parsed.language.clone(),
                            alias: None,
                            fresh: false,
                            callable: None,
                        });
                        function.parameters.push(value);
                    }
                }
            }
        }
        for b in param_bindings {
            facts.push_binding(b);
        }
    }
    for n in &all {
        let span = Span::of(*n);
        if matches!(
            n.kind(),
            "required_parameter"
                | "optional_parameter"
                | "parameter"
                | "parameter_declaration"
                | "variadic_parameter_declaration"
        ) {
            let Some(index) = owner(&facts.report.functions, span) else {
                continue;
            };
            let names: Vec<_> = if parsed.language == "go" {
                let mut c = n.walk();
                n.children_by_field_name("name", &mut c).collect()
            } else {
                n.child_by_field_name("pattern")
                    .or_else(|| n.child_by_field_name("name"))
                    .into_iter()
                    .collect()
            };
            for name in names.into_iter().filter_map(|n| {
                if matches!(n.kind(), "identifier" | "undefined") {
                    Some(n)
                } else if n.kind() == "mut_pattern" {
                    nodes(n)
                        .into_iter()
                        .find(|part| part.kind() == "identifier")
                } else {
                    None
                }
            }) {
                let parameter = facts.report.functions[index].parameters.len();
                let value = text(name, source).to_string();
                facts.report.functions[index].parameters.push(value.clone());
                facts.push_binding(Binding {
                    name: value,
                    range: Span::of(name),
                    scope: facts.report.functions[index].range,
                    function: Some(index),
                    parameter: Some(parameter),
                    mutable: true,
                    language: parsed.language.clone(),
                    type_name: n
                        .child_by_field_name("type")
                        .map(|t| text(t, source).to_string())
                        .unwrap_or_default(),
                    alias: None,
                    fresh: false,
                    callable: None,
                });
            }
        }
        if matches!(
            n.kind(),
            "variable_declarator"
                | "let_declaration"
                | "var_spec"
                | "const_spec"
                | "short_var_declaration"
                | "static_item"
                | "assignment"
        ) {
            let name = n
                .child_by_field_name("name")
                .or_else(|| n.child_by_field_name("pattern"))
                .or_else(|| n.child_by_field_name("left"));
            let value = n
                .child_by_field_name("value")
                .or_else(|| n.child_by_field_name("right"));
            if let Some(name) = name {
                let names: Vec<_> = if name.kind() == "expression_list" {
                    let mut c = name.walk();
                    name.named_children(&mut c).collect()
                } else {
                    vec![name]
                };
                for name in names
                    .into_iter()
                    .filter(|n| matches!(n.kind(), "identifier" | "undefined"))
                {
                    if parsed.language == "python" {
                        let function = owner(&facts.report.functions, span);
                        let declared_outer = all.iter().any(|declaration| {
                            matches!(
                                declaration.kind(),
                                "global_statement" | "nonlocal_statement"
                            ) && owner(&facts.report.functions, Span::of(*declaration)) == function
                                && nodes(*declaration).iter().any(|part| {
                                    part.kind() == "identifier"
                                        && text(*part, source) == text(name, source)
                                })
                        });
                        if declared_outer {
                            continue;
                        }
                    }
                    let value = value.and_then(|v| {
                        if v.kind() == "expression_list" && v.named_child_count() == 1 {
                            v.named_child(0)
                        } else {
                            Some(v)
                        }
                    });
                    let alias = value
                        .filter(|v| v.kind() == "identifier")
                        .map(|v| text(v, source).into());
                    let fresh = value.is_some_and(|v| {
                        matches!(
                            v.kind(),
                            "array"
                                | "object"
                                | "array_expression"
                                | "struct_expression"
                                | "composite_literal"
                                | "integer_literal"
                                | "number"
                                | "int_literal"
                                | "string"
                                | "string_literal"
                        )
                    });
                    let mutable = match parsed.language.as_str() {
                        "rust" => {
                            nodes(*n).iter().any(|x| x.kind() == "mutable_specifier")
                                || n.kind() == "static_item"
                        }
                        "typescript" | "javascript" => {
                            n.parent().is_some_and(|p| {
                                p.kind() == "variable_declaration"
                                    || text(p, source).starts_with("let ")
                            }) || value.is_some_and(|v| matches!(v.kind(), "array" | "object"))
                        }
                        _ => n.kind() != "const_spec",
                    };
                    facts.push_binding(Binding {
                        name: text(name, source).into(),
                        range: Span::of(name),
                        scope: scope(*n, Span::of(root)),
                        function: owner(&facts.report.functions, span),
                        parameter: None,
                        mutable,
                        language: parsed.language.clone(),
                        type_name: n
                            .child_by_field_name("type")
                            .map(|t| text(t, source).to_string())
                            .unwrap_or_default(),
                        alias,
                        fresh,
                        callable: value
                            .filter(|v| {
                                matches!(
                                    v.kind(),
                                    "arrow_function"
                                        | "function_expression"
                                        | "func_literal"
                                        | "closure_expression"
                                )
                            })
                            .map(Span::of),
                    });
                }
            }
        }
        if matches!(
            n.kind(),
            "function_definition"
                | "function_declaration"
                | "function_item"
                | "class_declaration"
                | "struct_item"
        ) {
            if let Some(name) = n.child_by_field_name("name") {
                facts.push_binding(Binding {
                    name: text(name, source).into(),
                    range: Span::of(name),
                    scope: scope(*n, Span::of(root)),
                    function: None,
                    parameter: None,
                    mutable: false,
                    language: parsed.language.clone(),
                    type_name: String::new(),
                    alias: None,
                    fresh: false,
                    callable: facts
                        .report
                        .functions
                        .iter()
                        .find(|f| f.range == span)
                        .map(|f| f.range),
                });
            }
        }
        extract_import(*n, source, &parsed.language, &mut facts.imports);
    }
    let divisions = captures
        .iter()
        .filter(|(_, capture, _)| *capture == "division")
        .map(|(_, _, node)| *node)
        .collect::<Vec<_>>();
    let mut write_spans: Vec<(Span, Option<usize>)> = all
        .iter()
        .filter(|n| {
            matches!(
                n.kind(),
                "assignment_expression"
                    | "augmented_assignment_expression"
                    | "assignment_statement"
                    | "compound_assignment_expr"
                    | "update_expression"
                    | "inc_statement"
                    | "dec_statement"
                    | "assignment"
                    | "augmented_assignment"
            )
        })
        .map(|n| {
            let s = Span::of(*n);
            (s, owner(&facts.report.functions, s))
        })
        .collect();
    write_spans.sort_by_key(|(s, _)| s.start);
    for (path, capture, node) in captures.iter().copied() {
        if node.has_error() || node.is_missing() {
            continue;
        }
        let defect = path.split('/').nth(2).unwrap_or("");
        let at = Span::of(node);
        match capture {
            "binding" => add(&mut facts,node,defect,Effect::LocalMutation,"Mutable binding; local mutation does not imply observable impurity.","syntax"),
            "write"|"update"|"receiver" => {
                let target=node.child_by_field_name("left").or_else(||node.child_by_field_name("argument")).or_else(||node.named_child(0));
                if let Some(target)=target {
                    let value=text(target,source);
                    let indirect=value.contains('.') || value.contains('[') || value.starts_with('*');
                    let effect=mutation(&facts,value,at,indirect);
                    add(&mut facts,node,defect,effect,"Write to a binding or referenced value.","binding-analysis");
                }
            }
            "alias" => add(&mut facts,node,defect,Effect::StructuralSignal,"Copy or clone may retain aliases; type and escape behavior are not proven.","candidate"),
            "loop" => {
                let loop_owner = owner(&facts.report.functions, at);
                let start_idx = write_spans.partition_point(|(s, _)| s.start < at.start);
                let has_write = write_spans[start_idx..]
                    .iter()
                    .take_while(|(s, _)| s.start < at.end)
                    .any(|(s, w_owner)| at.contains(*s) && *w_owner == loop_owner);
                if has_write {add(&mut facts,node,defect,Effect::StructuralSignal,"Loop contains state updates; ordering and iteration boundaries require review.","syntax");}
            }
            "receiver_signature" => add(&mut facts,node,defect,Effect::StructuralSignal,"Receiver permits mutation; signature alone does not prove a write.","syntax"),
            "numeric_cast" => {
                if let Some(callee)=node.child_by_field_name("function") {
                    if facts.resolve_binding(text(callee,source),at).is_none(){add(&mut facts,node,defect,Effect::StructuralSignal,"Numeric conversion may narrow or reinterpret a value.","syntax");}
                }
            }
            "interior" => add(&mut facts,node,defect,Effect::StructuralSignal,"Receiver field uses a potential interior-mutation method; field type is unresolved.","candidate"),
            "numeric" => add(&mut facts,node,defect,Effect::StructuralSignal,"Explicit narrowing, wrapping, or fixed-width arithmetic mechanism.","syntax"),
            "initialization" => add(&mut facts,node,defect,Effect::StructuralSignal,"Default or asserted initialization may require a domain invariant.","candidate"),
            "macro" | "embedding" => {
                if !(parsed.language == "rust" && is_benign_rust_stdlib_macro(node, source)) {
                    add(
                        &mut facts,
                        node,
                        defect,
                        Effect::StructuralSignal,
                        "Macro or embedding mechanism; expansion and dispatch behavior are not resolved.",
                        "candidate",
                    );
                }
            }
            "mixin" if facts.resolve_binding("Object",at).is_none() => {
                add(&mut facts,node,defect,Effect::StructuralSignal,"Object.assign mutates its target and may overwrite existing properties.","syntax");
            }
            "call" => {
                let Some(callee)=node.child_by_field_name("function") else {continue;};
                let args=node.child_by_field_name("arguments").map(|a| {let mut c=a.walk();a.named_children(&mut c).map(|n|text(n,source).to_string()).collect()}).unwrap_or_default();
                facts.calls.push(Call {range:at,owner:owner(&facts.report.functions,at),name:text(callee,source).into(),arguments:args});
                model_call(&mut facts,node,callee,source);
            }
            "reference" => {
                if parsed.language == "python" && node.parent().is_some_and(|parent| {
                    matches!(parent.kind(), "global_statement" | "nonlocal_statement" | "import_statement" | "import_from_statement" | "aliased_import" | "dotted_name")
                        || parent.kind() == "attribute" && parent.child_by_field_name("attribute") == Some(node)
                        || parent.kind() == "assignment" && parent.child_by_field_name("left") == Some(node)
                        || parent.kind() == "function_definition" && parent.child_by_field_name("name") == Some(node)
                }) { continue; }
                if let Some(b)=facts.resolve_binding(text(node,source),at) {
                    if b.mutable && b.range != at && b.function != owner(&facts.report.functions,at) {
                        add(&mut facts,node,"impure-functions",Effect::ExternalRead,"Read of mutable state outside this executable scope.","binding-analysis");
                    }
                }
            }
            _=>{}
        }
    }
    let imports: Vec<_> = facts
        .imports
        .iter()
        .map(|i| (i.local.clone(), i.module.clone(), i.symbol.clone()))
        .collect();
    let resolve_ref = |name: &str, at: Span| {
        facts.bindings_by_name.get(name).and_then(|indices| {
            indices
                .iter()
                .map(|&i| &facts.bindings[i])
                .filter(|b| {
                    b.scope.contains(at)
                        && (b.parameter.is_some()
                            || b.function.is_none()
                            || matches!(b.language.as_str(), "typescript" | "javascript")
                            || b.language == "python"
                            || b.range.start <= at.start)
                })
                .min_by_key(|b| (b.scope.len(), usize::MAX - b.range.start))
                .map(|b| b.range)
        })
    };
    crate::mutex::analyze(
        &captures,
        root,
        source,
        &mut facts.report,
        &imports,
        resolve_ref,
    );
    crate::shared::analyze(
        &captures,
        root,
        source,
        &mut facts.report,
        &imports,
        resolve_ref,
    );
    crate::contention::analyze(&captures, root, source, &mut facts.report, resolve_ref);
    crate::cache::analyze(&captures, root, source, &mut facts.report, resolve_ref);
    crate::pointer::analyze(&captures, root, source, &mut facts.report, resolve_ref);
    if let Some(lang) = crate::project::Lang::of(&parsed.language) {
        for function in all.iter().filter(|n| lang.functions().contains(&n.kind())) {
            let Some(body) = function.child_by_field_name("body") else {
                continue;
            };
            let Some((write, parameter)) = crate::replay::parameter_write(body, source, lang)
            else {
                continue;
            };
            let Some(collection) = facts.resolve_binding(&parameter, Span::of(write)) else {
                continue;
            };
            let Some(index) = collection.parameter else {
                continue;
            };
            let ty: String = collection.type_name.split_whitespace().collect();
            let modeled = match lang {
                crate::project::Lang::Rust => ty.starts_with("&mutHashMap<"),
                crate::project::Lang::TypeScript => ty.trim_start_matches(':').starts_with("Map<"),
                crate::project::Lang::JavaScript => crate::replay::javascript_map_argument(
                    *function,
                    index,
                    &all,
                    source,
                    |name, at| facts.resolve_binding(name, at).map(|b| b.range),
                ),
                _ => false,
            };
            if modeled {
                add(
                    &mut facts,
                    write,
                    "impure-functions",
                    Effect::ArgumentMutation(index),
                    "A keyed counter helper writes through its collection parameter.",
                    "binding-analysis",
                );
            }
        }
    }
    crate::division::analyze(&divisions, source, &mut facts.report);
    crate::unstructured::analyze(
        &captures,
        root,
        source,
        &mut facts.report,
        &imports,
        |name, at| {
            facts.bindings_by_name.get(name).and_then(|indices| {
                indices
                    .iter()
                    .map(|&i| &facts.bindings[i])
                    .filter(|b| {
                        b.scope.contains(at)
                            && (b.parameter.is_some()
                                || b.function.is_none()
                                || matches!(b.language.as_str(), "typescript" | "javascript")
                                || b.language == "python"
                                || b.range.start <= at.start)
                    })
                    .min_by_key(|b| (b.scope.len(), usize::MAX - b.range.start))
                    .map(|b| b.range)
            })
        },
    );
    facts.base_graph = Some(crate::state::extract_for(
        &facts.report.language,
        root,
        &facts.report.uri,
        &facts.source,
        |name, at| facts.resolve_binding(name, at).map(|b| b.range),
    ));
    if root.has_error() {
        facts.report.unresolved.push(Unresolved {
            range: Span::of(root),
            reason: "Syntax errors: results are partial.".into(),
        });
    }
    facts
}

fn extract_import(node: Node<'_>, source: &str, language: &str, imports: &mut Vec<Import>) {
    if matches!(language, "typescript" | "javascript") && node.kind() == "import_statement" {
        let Some(module) = node.child_by_field_name("source") else {
            return;
        };
        let module = text(module, source).trim_matches(['\'', '"']).to_string();
        for n in nodes(node) {
            if n.kind() == "import_specifier" {
                if let Some(name) = n.child_by_field_name("name") {
                    let alias = n.child_by_field_name("alias").unwrap_or(name);
                    imports.push(Import {
                        local: text(alias, source).into(),
                        symbol: Some(text(name, source).into()),
                        module: module.clone(),
                    });
                }
            } else if n.kind() == "namespace_import" {
                if let Some(name) = n.named_child(0) {
                    imports.push(Import {
                        local: text(name, source).into(),
                        symbol: None,
                        module: module.clone(),
                    });
                }
            }
        }
    } else if language == "go" && node.kind() == "import_spec" {
        if let Some(path) = node.child_by_field_name("path") {
            let module = text(path, source).trim_matches(['"', '`']);
            let local = node
                .child_by_field_name("name")
                .map(|n| text(n, source))
                .unwrap_or_else(|| module.rsplit('/').next().unwrap_or(module));
            imports.push(Import {
                local: local.into(),
                symbol: None,
                module: module.into(),
            });
        }
    } else if language == "rust" && node.kind() == "use_declaration" {
        if let Some(argument) = node.child_by_field_name("argument") {
            let value = text(argument, source);
            if !value.contains(['{', '*']) {
                let mut alias = value.split(" as ");
                let path = alias.next().unwrap();
                if let Some((module, symbol)) = path.rsplit_once("::") {
                    imports.push(Import {
                        local: alias.next().unwrap_or(symbol).into(),
                        symbol: Some(symbol.into()),
                        module: module.into(),
                    });
                }
            }
        }
    }
}

fn model_call(facts: &mut Facts, node: Node<'_>, callee: Node<'_>, source: &str) {
    let name = text(callee, source);
    let at = Span::of(node);
    let imported = |base: &str| {
        facts
            .imports
            .iter()
            .find(|i| i.local == base && facts.resolve_binding(base, at).is_none())
            .map(|i| i.module.as_str())
    };
    let nondeterministic = match facts.report.language.as_str() {
        "typescript" | "javascript" => {
            matches!(name, "Date.now" | "Math.random")
                && facts.resolve_binding(base_name(name), at).is_none()
        }
        "go" => name.split_once('.').is_some_and(|(base, method)| {
            matches!(
                (imported(base), method),
                (Some("time"), "Now")
                    | (
                        Some("math/rand" | "math/rand/v2"),
                        "Intn" | "Float64" | "Int"
                    )
            )
        }),
        "rust" => {
            matches!(
                name,
                "std::time::SystemTime::now" | "std::time::Instant::now"
            ) || name.split_once("::").is_some_and(|(base, method)| {
                method == "now"
                    && facts.imports.iter().any(|i| {
                        i.local == base
                            && i.module == "std::time"
                            && matches!(i.symbol.as_deref(), Some("SystemTime" | "Instant"))
                    })
                    && facts.resolve_binding(base, at).is_none()
            })
        }
        _ => false,
    };
    if nondeterministic {
        add(
            facts,
            node,
            "time-money-entropy",
            Effect::Nondeterminism,
            "Clock or entropy read from a resolved standard API.",
            "modeled-api",
        );
        return;
    }
    let args = node.child_by_field_name("arguments");
    if facts.report.language == "go"
        && name.split_once('.').is_some_and(|(base, method)| {
            imported(base) == Some("sort")
                && matches!(
                    method,
                    "Ints" | "Strings" | "Float64s" | "Slice" | "SliceStable"
                )
        })
    {
        if let Some(target) = args.and_then(|a| a.named_child(0)) {
            let effect = mutation(facts, text(target, source), at, true);
            add(
                facts,
                node,
                "impure-functions",
                effect,
                "Standard sort mutates its argument.",
                "modeled-api",
            );
            return;
        }
    }
    let object = callee
        .child_by_field_name("object")
        .or_else(|| callee.child_by_field_name("value"));
    let method = callee
        .child_by_field_name("property")
        .or_else(|| callee.child_by_field_name("field"));
    if let (Some(object), Some(method)) = (object, method) {
        if MUTATING_METHODS.contains(&text(method, source)) {
            let effect = mutation(facts, text(object, source), at, true);
            // Receiver methods need types; retain a candidate without propagating a guessed effect.
            let known = facts
                .resolve_binding(text(object, source), at)
                .is_some_and(|b| {
                    let ty = b.type_name.replace(' ', "");
                    match facts.report.language.as_str() {
                        "typescript" | "javascript" => {
                            ty.ends_with("[]")
                                && matches!(
                                    text(method, source),
                                    "sort"
                                        | "reverse"
                                        | "push"
                                        | "pop"
                                        | "splice"
                                        | "shift"
                                        | "unshift"
                                )
                        }
                        "rust" => {
                            ((ty.contains("Vec<") || ty.contains("["))
                                && matches!(
                                    text(method, source),
                                    "sort"
                                        | "sort_unstable"
                                        | "reverse"
                                        | "push"
                                        | "pop"
                                        | "insert"
                                        | "remove"
                                        | "clear"
                                        | "append"
                                        | "truncate"
                                        | "retain"
                                ))
                                || (ty.contains("Atomic")
                                    && matches!(
                                        text(method, source),
                                        "fetch_add" | "fetch_sub" | "store"
                                    ))
                                || (ty.contains("Cell<") && text(method, source) == "set")
                        }
                        _ => false,
                    }
                });
            add(
                facts,
                node,
                "impure-functions",
                if known {
                    effect
                } else {
                    Effect::StructuralSignal
                },
                if known {
                    "Modeled mutation of an explicitly typed receiver."
                } else {
                    "Potential mutating method; receiver type is not resolved."
                },
                if known { "modeled-api" } else { "candidate" },
            );
        }
    }
}

fn uri_path(uri: &str) -> Option<PathBuf> {
    Url::parse(uri).ok()?.to_file_path().ok()
}
fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in path.components() {
        match c {
            std::path::Component::ParentDir => {
                out.pop();
            }
            std::path::Component::CurDir => {}
            _ => out.push(c.as_os_str()),
        }
    }
    out
}
enum Target<'a> {
    Files(Vec<PathBuf>),
    Package(PathBuf, Option<&'a str>),
    Directory(PathBuf),
}
fn resolve(
    facts: &[Facts],
    paths: &[Option<PathBuf>],
    document: usize,
    call: &Call,
) -> Option<(usize, usize)> {
    let local = &facts[document];
    if !call.name.contains(['.', ':', '(', '[']) {
        if let Some(b) = local.resolve_binding(&call.name, call.range) {
            let range = b.callable?;
            let index = local
                .report
                .functions
                .iter()
                .position(|f| f.range == range)?;
            return local.resolvable[index].then_some((document, index));
        }
    }
    let path = paths[document].clone()?;
    let mut target_module = None;
    let mut target_symbol = call.name.as_str();
    for import in &local.imports {
        if local.resolve_binding(&import.local, call.range).is_some() {
            continue;
        }
        if import.symbol.is_some() && call.name == import.local {
            target_module = Some(import.module.as_str());
            target_symbol = import.symbol.as_deref()?;
            break;
        }
        if import.symbol.is_none() {
            if let Some(rest) = call.name.strip_prefix(&format!("{}.", import.local)) {
                target_module = Some(import.module.as_str());
                target_symbol = rest;
                break;
            }
        }
    }
    let target = match local.report.language.as_str() {
        "typescript" | "javascript" => {
            let module = target_module.filter(|m| m.starts_with('.'))?;
            let base = normalize(&path.parent()?.join(module));
            let extensions = if local.report.language == "javascript" {
                &["js", "mjs", "cjs"][..]
            } else {
                &["ts"][..]
            };
            Target::Files(
                extensions
                    .iter()
                    .flat_map(|ext| [base.with_extension(ext), base.join(format!("index.{ext}"))])
                    .collect(),
            )
        }
        "go" => match target_module {
            None if call.name.contains('.') => return None,
            None => Target::Package(path.parent()?.to_path_buf(), package(&local.source)),
            Some(module) => {
                let (root, name) = go_module(&path)?;
                let relative = module.strip_prefix(&format!("{name}/"))?;
                Target::Directory(root.join(relative))
            }
        },
        "rust" => {
            let parts: Vec<_> = target_module?.split("::").collect();
            if parts.first() != Some(&"crate") && parts.first() != Some(&"self") {
                return None;
            }
            let mut base = path.parent()?.to_path_buf();
            if parts[0] == "crate" {
                while !base.join("lib.rs").exists() && !base.join("main.rs").exists() {
                    if !base.pop() {
                        return None;
                    }
                }
            }
            for part in &parts[1..] {
                base.push(part);
            }
            Target::Files(vec![base.with_extension("rs"), base.join("mod.rs")])
        }
        _ => return None,
    };
    let mut targets = vec![];
    for (d, other) in facts.iter().enumerate() {
        if d == document || other.report.language != local.report.language {
            continue;
        }
        let Some(other_path) = paths[d].as_deref() else {
            continue;
        };
        let eligible = match &target {
            Target::Files(files) => files.iter().any(|f| f == other_path),
            Target::Package(directory, name) => {
                other_path.parent() == Some(directory.as_path()) && *name == package(&other.source)
            }
            Target::Directory(directory) => other_path.parent() == Some(directory.as_path()),
        };
        if eligible {
            for (f, function) in other.report.functions.iter().enumerate() {
                let is_top = other.resolvable[f]
                    && !other.report.functions.iter().any(|outer| {
                        outer.range != function.range && outer.range.contains(function.range)
                    });
                let exported =
                    !matches!(local.report.language.as_str(), "typescript" | "javascript")
                        || other.source[..function.range.start]
                            .trim_end()
                            .ends_with("export")
                        || other.source[..function.range.start]
                            .trim_end()
                            .ends_with("export async");
                if function.name == target_symbol && is_top && exported {
                    targets.push((d, f));
                }
            }
        }
    }
    (targets.len() == 1).then(|| targets[0])
}
fn go_module(path: &Path) -> Option<(PathBuf, String)> {
    let mut directory = path.parent()?;
    loop {
        if let Ok(contents) = std::fs::read_to_string(directory.join("go.mod")) {
            let name = contents
                .lines()
                .find_map(|l| l.trim().strip_prefix("module "))?
                .trim()
                .trim_matches('"')
                .to_string();
            return Some((directory.to_path_buf(), name));
        }
        directory = directory.parent()?;
    }
}
fn package(source: &str) -> Option<&str> {
    source
        .lines()
        .find_map(|l| l.trim().strip_prefix("package "))
        .map(str::trim)
}

fn propagate(facts: &mut [Facts], deadline: Option<std::time::Instant>) -> bool {
    let expired = || deadline.is_some_and(|end| std::time::Instant::now() >= end);
    let paths: Vec<_> = facts.iter().map(|f| uri_path(&f.report.uri)).collect();
    let mut edges = vec![];
    for (d, document) in facts.iter().enumerate() {
        for call in &document.calls {
            if expired() {
                return false;
            }
            if let Some(target) = resolve(facts, &paths, d, call) {
                edges.push((d, call.clone(), target));
            }
        }
    }
    let resolved: BTreeSet<_> = edges.iter().map(|(d, c, _)| (*d, c.range)).collect();
    for (d, document) in facts.iter_mut().enumerate() {
        for call in &document.calls {
            if expired() {
                return false;
            }
            if !resolved.contains(&(d, call.range))
                && !document.report.findings.iter().any(|f| {
                    f.trigger == call.range
                        && matches!(f.resolution.as_str(), "modeled-api" | "local-literal")
                })
            {
                document.report.unresolved.push(Unresolved {
                    range: call.range,
                    reason: format!("Unresolved call: {} (not assumed pure)", call.name),
                });
            }
        }
    }
    const MAX_PROPAGATION_PASSES: usize = 64;
    for _ in 0..MAX_PROPAGATION_PASSES {
        let mut unknown = Vec::new();
        for (d, call, (target_doc, target_func)) in &edges {
            if expired() {
                return false;
            }
            let target = &facts[*target_doc].report.functions[*target_func];
            if facts[*target_doc]
                .report
                .unresolved
                .iter()
                .any(|u| owner(&facts[*target_doc].report.functions, u.range) == Some(*target_func))
            {
                let reason = format!(
                    "Call to {} has unresolved downstream behavior.",
                    target.name
                );
                if !facts[*d]
                    .report
                    .unresolved
                    .iter()
                    .any(|u| u.range == call.range && u.reason == reason)
                {
                    unknown.push((
                        *d,
                        Unresolved {
                            range: call.range,
                            reason,
                        },
                    ));
                }
            }
        }
        if unknown.is_empty() {
            break;
        }
        for (d, unknown) in unknown {
            facts[d].report.unresolved.push(unknown);
        }
    }
    type EffectKey = (
        usize,
        Span,
        Option<Span>,
        String,
        Vec<(String, Span, String)>,
    );
    let mut seen_effects: HashSet<EffectKey> = HashSet::new();
    for (d, doc) in facts.iter().enumerate() {
        for f in &doc.report.findings {
            let ev_key: Vec<(String, Span, String)> = f
                .evidence
                .iter()
                .map(|e| (e.uri.clone(), e.range, e.rule_id.clone()))
                .collect();
            seen_effects.insert((
                d,
                f.trigger,
                f.function,
                format!("{:?}:{}", f.effect, f.origin),
                ev_key,
            ));
        }
    }
    for _ in 0..MAX_PROPAGATION_PASSES {
        let mut pending = vec![];
        for (d, call, (target_doc, target_func)) in &edges {
            if expired() {
                return false;
            }
            let target = &facts[*target_doc].report.functions[*target_func];
            for finding in &facts[*target_doc].report.findings {
                if expired() {
                    return false;
                }
                if finding.function != Some(target.range)
                    || (!finding.effect.observable() && !crate::unstructured::propagates(finding))
                {
                    continue;
                }
                let local = &facts[*d];
                if finding
                    .call_path
                    .iter()
                    .any(|e| e.uri == local.report.uri && e.range == call.range)
                {
                    continue;
                }
                let effect = if let Effect::ArgumentMutation(parameter) = finding.effect {
                    let Some(argument) = call.arguments.get(parameter) else {
                        continue;
                    };
                    let b = local.resolve_binding(base_name(argument), call.range);
                    if b.is_some_and(|b| b.fresh && b.function == call.owner) {
                        Effect::LocalMutation
                    } else {
                        mutation(local, argument, call.range, true)
                    }
                } else if finding.effect == Effect::ReceiverMutation {
                    continue;
                } else {
                    finding.effect.clone()
                };
                if effect == Effect::StructuralSignal && !crate::unstructured::propagates(finding) {
                    continue;
                }
                let mut propagated = finding.clone();
                propagated.trigger = call.range;
                if propagated.shared_state.is_some() || crate::unstructured::propagates(finding) {
                    propagated.blast_radius = vec![call.range];
                }
                propagated.function = call.owner.map(|i| local.report.functions[i].range);
                propagated.effect = effect;
                propagated.origin = "propagated".into();
                propagated.resolution = "resolved-call".into();
                propagated.explanation = format!(
                    "{} calls {}; {}",
                    call.owner
                        .map(|i| local.report.functions[i].name.as_str())
                        .unwrap_or("<module>"),
                    target.name,
                    finding.explanation
                );
                propagated.call_path.insert(
                    0,
                    Evidence {
                        uri: local.report.uri.clone(),
                        range: call.range,
                        rule_id: finding.rule_id.clone(),
                    },
                );
                propagated.tier = crate::rules::classify_tier(&propagated);
                let ev_key: Vec<(String, Span, String)> = propagated
                    .evidence
                    .iter()
                    .map(|e| (e.uri.clone(), e.range, e.rule_id.clone()))
                    .collect();
                let key = (
                    *d,
                    propagated.trigger,
                    propagated.function,
                    format!("{:?}:{}", propagated.effect, propagated.origin),
                    ev_key,
                );
                if seen_effects.insert(key) {
                    pending.push((*d, propagated));
                }
            }
        }
        if pending.is_empty() {
            break;
        }
        for (d, finding) in pending {
            facts[d].report.findings.push(finding);
        }
    }
    true
}

pub const SUPPORTED_LANGUAGES: &[&str] = &[
    #[cfg(feature = "go")]
    "go",
    #[cfg(feature = "rust")]
    "rust",
    #[cfg(feature = "typescript")]
    "typescript",
    #[cfg(feature = "javascript")]
    "javascript",
    #[cfg(feature = "python")]
    "python",
];

#[cfg(all(test, feature = "rust"))]
mod batch_tests {
    use super::*;

    #[test]
    fn expired_batch_keeps_local_results_and_runs_later_analysis() {
        let mut engine = Engine::new().unwrap();
        let uri = "file:///demo.rs";
        engine
            .set(
                uri.into(),
                "rust",
                "fn answer(n: i32) -> i32 { let mut v = n; v += 1; v / 0 }".into(),
                Some(1),
            )
            .unwrap();
        let mut local = Vec::new();
        let report = engine.report_with_batches(
            &mut |_, _, _, _, _, _| {},
            Some(&mut |doc, _| local = doc.findings.clone()),
            Some(std::time::Duration::ZERO),
        );
        assert!(local.iter().any(|f| f.defect == "divide-by-zero"));
        let doc = &report.documents[0];
        assert!(doc.findings.iter().any(|f| f.defect == "divide-by-zero"));
        assert!(doc
            .unresolved
            .iter()
            .any(|u| u.reason.contains("timed out")));
        assert!(!doc.annotations.is_empty());
        assert!(engine.report().documents[0]
            .unresolved
            .iter()
            .all(|u| !u.reason.contains("timed out")));
    }
}
