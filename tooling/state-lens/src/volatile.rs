use crate::model::{Effect, Evidence, Finding, FindingAssessment, Span};
use crate::project::*;
use std::collections::{BTreeMap, BTreeSet};
use tree_sitter::Node;

pub(crate) const DEFECT: &str = "volatile-properties";
const FAMILY: &str = "mutated-state";
const CALLER_OBSERVES_MUTATION: &str = "caller-observes-mutation";
const STALE_BOUNDS_CHECK: &str = "stale-bounds-check";
const WRITABLE_SECURITY_STATE: &str = "writable-security-state";
const STALE_INDEX_CWE: &str = "CWE-129";
const CRITICAL_STATE_CWE: &str = "CWE-642";
const DIRECT: &str = "direct";
const RESOLUTION: &str = "collection-contract";
const MAX_SUMMARY_ROUNDS: usize = 8;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Op {
    Reorder,
    Shrink,
    Grow,
    Write,
}
impl Op {
    fn verb(self) -> &'static str {
        match self {
            Self::Reorder => "reorders",
            Self::Shrink => "shrinks",
            Self::Grow => "grows",
            Self::Write => "overwrites",
        }
    }
}

const ECMASCRIPT_METHODS: &[(&str, Op)] = &[
    ("sort", Op::Reorder),
    ("reverse", Op::Reorder),
    ("pop", Op::Shrink),
    ("shift", Op::Shrink),
    ("splice", Op::Shrink),
    ("push", Op::Grow),
    ("unshift", Op::Grow),
    ("add", Op::Grow),
    ("set", Op::Grow),
    ("fill", Op::Write),
    ("copyWithin", Op::Write),
];
const PYTHON_METHODS: &[(&str, Op)] = &[
    ("sort", Op::Reorder),
    ("reverse", Op::Reorder),
    ("pop", Op::Shrink),
    ("remove", Op::Shrink),
    ("clear", Op::Shrink),
    ("append", Op::Grow),
    ("extend", Op::Grow),
    ("insert", Op::Grow),
    ("add", Op::Grow),
    ("update", Op::Grow),
];
const RUST_METHODS: &[(&str, Op)] = &[
    ("sort", Op::Reorder),
    ("sort_by", Op::Reorder),
    ("sort_by_key", Op::Reorder),
    ("sort_unstable", Op::Reorder),
    ("reverse", Op::Reorder),
    ("pop", Op::Shrink),
    ("remove", Op::Shrink),
    ("swap_remove", Op::Shrink),
    ("truncate", Op::Shrink),
    ("retain", Op::Shrink),
    ("clear", Op::Shrink),
    ("dedup", Op::Shrink),
    ("drain", Op::Shrink),
    ("push", Op::Grow),
    ("insert", Op::Grow),
    ("extend", Op::Grow),
    ("append", Op::Grow),
];
const GO_FUNCTIONS: &[(&str, Op)] = &[
    ("sort.Ints", Op::Reorder),
    ("sort.Strings", Op::Reorder),
    ("sort.Float64s", Op::Reorder),
    ("sort.Slice", Op::Reorder),
    ("sort.SliceStable", Op::Reorder),
    ("sort.Sort", Op::Reorder),
    ("slices.Sort", Op::Reorder),
    ("slices.SortFunc", Op::Reorder),
    ("slices.SortStableFunc", Op::Reorder),
    ("slices.Reverse", Op::Reorder),
];
const GO_APPEND: &str = "append";
const ECMASCRIPT_MEMBERSHIP: &[&str] = &["includes", "has", "indexOf"];
const PYTHON_MEMBERSHIP: &[&str] = &["count", "__contains__"];
const RUST_MEMBERSHIP: &[&str] = &["contains", "contains_key"];
const GO_MEMBERSHIP: &[&str] = &["slices.Contains", "slices.ContainsFunc", "slices.Index"];
const PYTHON_IN: &str = "in";
const RECEIVER_SELVES: &[&str] = &["self", "this"];
const EARLY_EXITS: &[&str] = &[
    "return_statement",
    "return_expression",
    "throw_statement",
    "raise_statement",
    "continue_statement",
    "continue_expression",
    "break_statement",
    "break_expression",
];
const CONDITIONALS: &[&str] = &["if_statement", "if_expression"];
const STATEMENT_EXPRESSIONS: &[&str] = &["expression_statement"];
const RETURNS: &[&str] = &["return_statement", "return_expression"];
const ASSIGNMENTS: &[&str] = &[
    "assignment_expression",
    "assignment",
    "assignment_statement",
    "short_var_declaration",
    "variable_declarator",
    "let_declaration",
];
const INDEXES: &[&str] = &["subscript_expression", "subscript", "index_expression"];
const ROOT_DECLARATIONS: &[&str] = &[
    "variable_declarator",
    "assignment",
    "var_spec",
    "static_item",
    "const_item",
];
const RUST_VISIBILITY: &str = "visibility_modifier";
const RUST_BLOCK: &str = "block";
const RUST_FUNCTION: &str = "function_item";
const ECMASCRIPT_EXPORT: &str = "export_statement";
const PRIVATE_PREFIX: char = '_';

struct Event {
    module: usize,
    range: Span,
    target: String,
    op: Op,
}

type Key = (usize, Span);
type CallEffect<'a> = (String, Op, (usize, Span), (usize, Node<'a>));
type Summary = BTreeMap<usize, BTreeMap<Op, (usize, Span)>>;

fn leading_identifier(raw: &str) -> &str {
    let raw = raw
        .trim_start_matches(['&', '*', '('])
        .trim_start_matches("mut ")
        .trim_start();
    let end = raw
        .find(|c: char| !(c.is_alphanumeric() || c == '_' || c == '$'))
        .unwrap_or(raw.len());
    &raw[..end]
}

fn methods(lang: Lang) -> &'static [(&'static str, Op)] {
    match lang {
        Lang::JavaScript | Lang::TypeScript => ECMASCRIPT_METHODS,
        Lang::Python => PYTHON_METHODS,
        Lang::Rust => RUST_METHODS,
        Lang::Go => &[],
    }
}

fn field<'a>(node: Node<'a>, names: &[&str]) -> Option<Node<'a>> {
    names.iter().find_map(|n| node.child_by_field_name(n))
}

fn object_of(node: Node<'_>) -> Option<Node<'_>> {
    field(node, &["object", "value", "operand"]).or_else(|| node.named_child(0))
}

struct Analysis<'p, 'a> {
    project: &'p Project<'a>,
    summaries: BTreeMap<Key, Summary>,
}

impl<'p, 'a> Analysis<'p, 'a> {
    fn events(&self, index: usize, nodes: &[Node<'a>]) -> Vec<Event> {
        let Some(module) = self.project.module(index) else {
            return vec![];
        };
        let mut events = vec![];
        let push = |events: &mut Vec<Event>, target: &str, op: Op, range: Span| {
            if !target.is_empty() && !RECEIVER_SELVES.contains(&target) {
                events.push(Event {
                    module: index,
                    range,
                    target: target.to_string(),
                    op,
                });
            }
        };
        for &node in nodes {
            if self.project.expired() {
                break;
            }
            match node.kind() {
                k if module.lang.calls().contains(&k) => {
                    let Some(callee) = node.child_by_field_name("function") else {
                        continue;
                    };
                    if module.lang == Lang::Go {
                        let name = module.canonical(callee).unwrap_or_default();
                        if let Some((_, op)) = GO_FUNCTIONS.iter().find(|(n, _)| *n == name) {
                            if let Some(first) = arguments(node).first() {
                                push(
                                    &mut events,
                                    leading_identifier(module.text(*first)),
                                    *op,
                                    Span::of(node),
                                );
                            }
                        }
                        continue;
                    }
                    let Some(object) = field(callee, &["object", "value"]) else {
                        continue;
                    };
                    let Some(property) = field(callee, &["property", "attribute", "field"]) else {
                        continue;
                    };
                    if let Some((_, op)) = methods(module.lang)
                        .iter()
                        .find(|(n, _)| *n == module.text(property))
                    {
                        push(
                            &mut events,
                            leading_identifier(module.text(object)),
                            *op,
                            Span::of(node),
                        );
                    }
                }
                k if ASSIGNMENTS.contains(&k) => {
                    let (Some(left), right) = (
                        field(node, &["left", "name", "pattern"]),
                        field(node, &["right", "value"]),
                    ) else {
                        continue;
                    };
                    let left = if left.kind() == "expression_list" && left.named_child_count() == 1
                    {
                        left.named_child(0).unwrap()
                    } else {
                        left
                    };
                    let right = right.map(|r| {
                        if r.kind() == "expression_list" && r.named_child_count() == 1 {
                            r.named_child(0).unwrap()
                        } else {
                            r
                        }
                    });
                    if INDEXES.contains(&left.kind()) {
                        if let Some(object) = object_of(left) {
                            push(
                                &mut events,
                                leading_identifier(module.text(object)),
                                Op::Write,
                                Span::of(node),
                            );
                        }
                        continue;
                    }
                    let Some(right) = right else { continue };
                    let target = leading_identifier(module.text(left));
                    if module.lang == Lang::Go && right.kind() == "slice_expression" {
                        if right
                            .child_by_field_name("operand")
                            .is_some_and(|o| leading_identifier(module.text(o)) == target)
                        {
                            push(&mut events, target, Op::Shrink, Span::of(node));
                        }
                    } else if module.lang == Lang::Go && right.kind() == "call_expression" {
                        let is_append = right
                            .child_by_field_name("function")
                            .is_some_and(|f| module.text(f) == GO_APPEND);
                        if is_append
                            && arguments(right)
                                .first()
                                .is_some_and(|a| leading_identifier(module.text(*a)) == target)
                        {
                            push(&mut events, target, Op::Grow, Span::of(node));
                        }
                    }
                }
                "delete_statement" => {
                    for target in walk(node).into_iter().filter(|n| n.kind() == "subscript") {
                        if let Some(object) = object_of(target) {
                            push(
                                &mut events,
                                leading_identifier(module.text(object)),
                                Op::Shrink,
                                Span::of(node),
                            );
                        }
                    }
                }
                _ => {}
            }
        }
        events
    }

    fn assigned_between(
        &self,
        module: &Module<'a>,
        scope: Node<'a>,
        name: &str,
        start: usize,
        end: usize,
    ) -> bool {
        walk(scope).into_iter().any(|n| {
            ASSIGNMENTS.contains(&n.kind())
                && n.start_byte() >= start
                && n.end_byte() <= end
                && field(n, &["left", "name", "pattern"]).is_some_and(|l| {
                    let l = if l.kind() == "expression_list" && l.named_child_count() == 1 {
                        l.named_child(0).unwrap()
                    } else {
                        l
                    };
                    l.kind() == "identifier" && module.text(l) == name
                })
        })
    }

    fn argument_name(module: &Module<'a>, argument: Node<'a>) -> Option<String> {
        let name = leading_identifier(module.text(argument));
        let compacted = compact(module.text(argument));
        let plain = compacted
            .trim_start_matches(['&', '*'])
            .trim_start_matches("mut");
        (!name.is_empty() && plain == name).then(|| name.to_string())
    }

    fn functions(&self) -> Vec<(usize, Node<'a>)> {
        let mut out = vec![];
        for (index, module) in self.project.modules.iter().enumerate() {
            let Some(module) = module else { continue };
            for &node in &module.all {
                if module.lang.functions().contains(&node.kind()) {
                    out.push((index, node));
                }
            }
        }
        out
    }

    fn summarize(&mut self) {
        let functions = self.functions();
        for &(index, function) in &functions {
            if self.project.expired() {
                return;
            }
            let module = self.project.module(index).unwrap();
            let names: Vec<String> = parameters(function)
                .iter()
                .map(|p| module.text(*p).to_string())
                .collect();
            let mut summary = Summary::new();
            for event in self.events(index, &walk(function)) {
                let Some(position) = names.iter().position(|n| *n == event.target) else {
                    continue;
                };
                let deref_reslice = module.lang == Lang::Go
                    && event.op == Op::Shrink
                    && !module
                        .text(function)
                        .contains(&format!("*{}", event.target));
                let go_header = module.lang == Lang::Go && event.op == Op::Grow;
                if deref_reslice
                    || go_header
                    || self.assigned_between(
                        module,
                        function,
                        &event.target,
                        function.start_byte(),
                        event.range.start,
                    ) && !(module.lang == Lang::Go && event.op == Op::Shrink)
                {
                    continue;
                }
                summary
                    .entry(position)
                    .or_default()
                    .entry(event.op)
                    .or_insert((event.module, event.range));
            }
            self.summaries.insert((index, Span::of(function)), summary);
        }
        for _ in 0..MAX_SUMMARY_ROUNDS {
            if self.project.expired() {
                return;
            }
            let mut changed = false;
            for &(index, function) in &functions {
                if self.project.expired() {
                    return;
                }
                let module = self.project.module(index).unwrap();
                let names: Vec<String> = parameters(function)
                    .iter()
                    .map(|p| module.text(*p).to_string())
                    .collect();
                let mut additions: Vec<(usize, Op, (usize, Span))> = vec![];
                for call in module.calls_in(&walk(function)) {
                    let Some((target, callee)) = self.project.resolve_call(index, &call) else {
                        continue;
                    };
                    let Some(callee_summary) = self.summaries.get(&(target, Span::of(callee)))
                    else {
                        continue;
                    };
                    for (position, argument) in call.args.iter().enumerate() {
                        let Some(name) = Self::argument_name(module, *argument) else {
                            continue;
                        };
                        let Some(parameter) = names.iter().position(|n| *n == name) else {
                            continue;
                        };
                        if self.assigned_between(
                            module,
                            function,
                            &name,
                            function.start_byte(),
                            call.range.start,
                        ) {
                            continue;
                        }
                        for (op, witness) in callee_summary.get(&position).into_iter().flatten() {
                            additions.push((parameter, *op, *witness));
                        }
                    }
                }
                let summary = self
                    .summaries
                    .entry((index, Span::of(function)))
                    .or_default();
                for (parameter, op, witness) in additions {
                    if let std::collections::btree_map::Entry::Vacant(slot) =
                        summary.entry(parameter).or_default().entry(op)
                    {
                        slot.insert(witness);
                        changed = true;
                    }
                }
            }
            if !changed {
                break;
            }
        }
    }

    fn call_effects(&self, index: usize, call: &Call<'a>) -> Vec<CallEffect<'a>> {
        let Some(module) = self.project.module(index) else {
            return vec![];
        };
        let Some((target, callee)) = self.project.resolve_call(index, call) else {
            return vec![];
        };
        let Some(summary) = self.summaries.get(&(target, Span::of(callee))) else {
            return vec![];
        };
        let mut out = vec![];
        for (position, argument) in call.args.iter().enumerate() {
            let Some(name) = Self::argument_name(module, *argument) else {
                continue;
            };
            for (op, witness) in summary.get(&position).into_iter().flatten() {
                out.push((name.clone(), *op, *witness, (target, callee)));
            }
        }
        out
    }
}

fn returns_value(module: &Module<'_>, function: Node<'_>) -> bool {
    if function.kind() == "arrow_function"
        && function
            .child_by_field_name("body")
            .is_some_and(|b| b.kind() != "statement_block")
    {
        return true;
    }
    if module.lang == Lang::Go {
        return function.child_by_field_name("result").is_some();
    }
    if module.lang == Lang::Rust && function.child_by_field_name("return_type").is_some() {
        return true;
    }
    walk(function).into_iter().any(|n| {
        RETURNS.contains(&n.kind())
            && n.named_child_count() > 0
            && module.enclosing_function(n) == Some(function)
    })
}

fn result_used(call: Node<'_>) -> bool {
    call.parent()
        .is_some_and(|p| !STATEMENT_EXPRESSIONS.contains(&p.kind()))
}

fn scope_root<'a>(module: &Module<'a>, node: Node<'a>) -> Node<'a> {
    module
        .enclosing_function(node)
        .unwrap_or(module.source.root)
}

fn evidence(project: &Project<'_>, module: usize, range: Span, rule: &str) -> Option<Evidence> {
    Some(Evidence {
        uri: project.module(module)?.source.uri.to_string(),
        range,
        rule_id: rule.to_string(),
    })
}

fn line(module: &Module<'_>, range: Span) -> usize {
    module.source.text[..range.start].matches('\n').count() + 1
}

fn finding(
    module: &Module<'_>,
    mechanism: &str,
    trigger: Span,
    effect: Effect,
    explanation: String,
    evidence: Vec<Evidence>,
    cwes: &[&str],
) -> Finding {
    let rule_id = format!("{}.{FAMILY}.{DEFECT}", module.source.language);
    Finding {
        tier: crate::model::SignalTier::ObservableState,
        assessment: FindingAssessment::Candidate,
        shared_state: None,
        state_trace: None,
        division_risk: None,
        rule_id,
        family: FAMILY.into(),
        compound: None,
        defect: DEFECT.into(),
        mechanism: Some(mechanism.into()),
        blast_radius: vec![],
        trigger,
        function: module
            .source
            .functions
            .iter()
            .filter(|f| f.contains(trigger))
            .min_by_key(|f| f.len())
            .copied(),
        effect,
        origin: DIRECT.into(),
        resolution: RESOLUTION.into(),
        explanation,
        evidence,
        call_path: vec![],
        related_cwes: cwes.iter().map(|c| c.to_string()).collect(),
    }
}

fn caller_observes_mutation(analysis: &Analysis<'_, '_>, found: &mut Vec<(usize, Finding)>) {
    let project = analysis.project;
    for (index, module) in project.modules.iter().enumerate() {
        if project.expired() {
            return;
        }
        let Some(module) = module else { continue };
        if module.lang == Lang::Rust {
            continue;
        }
        for call in module.calls_in(&module.all) {
            if project.expired() {
                return;
            }
            let Some(call_node) = call.at.parent() else {
                continue;
            };
            if !result_used(call_node) {
                continue;
            }
            for (name, op, witness, (target, callee)) in analysis.call_effects(index, &call) {
                let Some(callee_module) = project.module(target) else {
                    continue;
                };
                if !returns_value(callee_module, callee) {
                    continue;
                }
                let scope = scope_root(module, call_node);
                let later = module.all.iter().find(|n| {
                    n.kind() == "identifier"
                        && module.text(**n) == name
                        && n.start_byte() >= call.range.end
                        && scope_root(module, **n) == scope
                });
                let Some(later) = later else { continue };
                let rebinds = later.parent().is_some_and(|p| {
                    ASSIGNMENTS.contains(&p.kind())
                        && field(p, &["left", "name", "pattern"]) == Some(*later)
                });
                if rebinds {
                    continue;
                }
                let callee_name = callee
                    .child_by_field_name("name")
                    .map(|n| text(n, callee_module.source.text))
                    .unwrap_or("the callee");
                let rule = format!("{}.{FAMILY}.{DEFECT}", module.source.language);
                let evidence = [
                    evidence(project, witness.0, witness.1, &rule),
                    evidence(project, index, call.range, &rule),
                    evidence(project, index, Span::of(*later), &rule),
                ]
                .into_iter()
                .flatten()
                .collect();
                found.push((
                    index,
                    finding(
                        module,
                        CALLER_OBSERVES_MUTATION,
                        call.range,
                        Effect::StructuralSignal,
                        format!(
                            "`{callee_name}` returns a result but also {} the caller's `{name}` in place; the caller reads `{name}` again at line {} and sees the changed collection.",
                            op.verb(),
                            line(module, Span::of(*later))
                        ),
                        evidence,
                        &[],
                    ),
                ));
                break;
            }
        }
    }
}

fn length_form(lang: Lang, collection: &str) -> String {
    match lang {
        Lang::JavaScript | Lang::TypeScript => format!("{collection}.length"),
        Lang::Python | Lang::Go => format!("len({collection})"),
        Lang::Rust => format!("{collection}.len()"),
    }
}

fn mentions(module: &Module<'_>, condition: Node<'_>, index: &str, collection: &str) -> bool {
    compact(module.text(condition)).contains(&length_form(module.lang, collection))
        && walk(condition)
            .iter()
            .any(|n| n.kind() == "identifier" && module.text(*n) == index)
}

fn guards<'a>(
    module: &Module<'a>,
    node: Node<'a>,
    index: &str,
    collection: &str,
    after: usize,
) -> Option<Node<'a>> {
    let scope = scope_root(module, node);
    module
        .all
        .iter()
        .filter(|g| {
            CONDITIONALS.contains(&g.kind())
                && g.start_byte() >= after
                && g.start_byte() < node.start_byte()
        })
        .filter(|g| scope_root(module, **g) == scope)
        .filter(|g| {
            g.child_by_field_name("condition")
                .is_some_and(|c| mentions(module, c, index, collection))
        })
        .filter(|g| {
            let inside = g
                .child_by_field_name("consequence")
                .is_some_and(|c| Span::of(c).contains(Span::of(node)));
            let exits = g.end_byte() <= node.start_byte()
                && g.child_by_field_name("consequence")
                    .is_some_and(|c| walk(c).iter().any(|n| EARLY_EXITS.contains(&n.kind())));
            inside || exits
        })
        .copied()
        .max_by_key(|g| g.start_byte())
}

fn stale_bounds_check(analysis: &Analysis<'_, '_>, found: &mut Vec<(usize, Finding)>) {
    let project = analysis.project;
    for (index, module) in project.modules.iter().enumerate() {
        if project.expired() {
            return;
        }
        let Some(module) = module else { continue };
        for &access in module.all.iter().filter(|n| INDEXES.contains(&n.kind())) {
            if project.expired() {
                return;
            }
            if access.parent().is_some_and(|p| {
                ASSIGNMENTS.contains(&p.kind()) && field(p, &["left"]) == Some(access)
            }) {
                continue;
            }
            let Some(object) = object_of(access) else {
                continue;
            };
            let key = field(access, &["index", "subscript"]).or_else(|| access.named_child(1));
            let Some(key) = key.filter(|k| k.kind() == "identifier") else {
                continue;
            };
            let (collection, position) = (
                leading_identifier(module.text(object)).to_string(),
                module.text(key).to_string(),
            );
            if collection.is_empty() || RECEIVER_SELVES.contains(&collection.as_str()) {
                continue;
            }
            let Some(guard) = guards(module, access, &position, &collection, 0) else {
                continue;
            };
            let condition_end = guard
                .child_by_field_name("condition")
                .map(|c| c.end_byte())
                .unwrap_or(guard.start_byte());
            let scope = scope_root(module, access);
            let between: Vec<Node<'_>> = walk(scope)
                .into_iter()
                .filter(|n| n.start_byte() >= condition_end && n.end_byte() <= access.start_byte())
                .collect();
            let mut shrink: Option<(Span, (usize, Span))> = None;
            for event in analysis.events(index, &between) {
                if event.target == collection && event.op == Op::Shrink {
                    shrink.get_or_insert((event.range, (index, event.range)));
                }
            }
            for call in module.calls_in(&between) {
                for (name, op, witness, _) in analysis.call_effects(index, &call) {
                    if name == collection && op == Op::Shrink {
                        shrink.get_or_insert((call.range, witness));
                    }
                }
            }
            let Some((site, witness)) = shrink else {
                continue;
            };
            if guards(module, access, &position, &collection, site.end).is_some()
                || analysis.assigned_between(
                    module,
                    scope,
                    &position,
                    condition_end,
                    access.start_byte(),
                )
            {
                continue;
            }
            let rule = format!("{}.{FAMILY}.{DEFECT}", module.source.language);
            let evidence = [
                evidence(
                    project,
                    index,
                    Span::of(guard.child_by_field_name("condition").unwrap_or(guard)),
                    &rule,
                ),
                evidence(project, index, site, &rule),
                evidence(project, witness.0, witness.1, &rule),
                evidence(project, index, Span::of(access), &rule),
            ]
            .into_iter()
            .flatten()
            .collect();
            found.push((
                index,
                finding(
                    module,
                    STALE_BOUNDS_CHECK,
                    Span::of(access),
                    Effect::StructuralSignal,
                    format!(
                        "`{position}` was checked against `{collection}` at line {}, but line {} can shrink `{collection}` before `{}` uses the index without a fresh check.",
                        line(module, Span::of(guard)),
                        line(module, site),
                        compact(module.text(access))
                    ),
                    evidence,
                    &[STALE_INDEX_CWE],
                ),
            ));
        }
    }
}

fn locally_shadowed(module: &Module<'_>, name: &str, at: Node<'_>) -> bool {
    let root = Span::of(module.source.root);
    let at = Span::of(at);
    module.bindings.iter().any(|(n, scope, start)| {
        n == name && *scope != root && scope.contains(at) && *start <= at.start
    })
}

fn shared_collections(module: &Module<'_>) -> BTreeSet<String> {
    module
        .all
        .iter()
        .filter(|n| {
            ROOT_DECLARATIONS.contains(&n.kind()) && module.enclosing_function(**n).is_none()
        })
        .filter_map(|n| field(*n, &["name", "left"]))
        .filter(|n| n.kind() == "identifier")
        .map(|n| module.text(n).to_string())
        .collect()
}

fn membership<'a>(module: &Module<'a>, node: Node<'a>) -> Option<String> {
    match module.lang {
        Lang::Python if node.kind() == "comparison_operator" => {
            let mut cursor = node.walk();
            let children: Vec<_> = node.children(&mut cursor).collect();
            let position = children.iter().position(|c| c.kind() == PYTHON_IN)?;
            children
                .get(position + 1)
                .map(|c| leading_identifier(module.text(*c)).to_string())
        }
        _ if module.lang.calls().contains(&node.kind()) => {
            let callee = node.child_by_field_name("function")?;
            if module.lang == Lang::Go {
                let name = module.canonical(callee)?;
                return GO_MEMBERSHIP
                    .contains(&name.as_str())
                    .then(|| {
                        arguments(node)
                            .first()
                            .map(|a| leading_identifier(module.text(*a)).to_string())
                    })
                    .flatten();
            }
            let object = field(callee, &["object", "value"])?;
            let property = field(callee, &["property", "attribute", "field"])?;
            let table = match module.lang {
                Lang::JavaScript | Lang::TypeScript => ECMASCRIPT_MEMBERSHIP,
                Lang::Python => PYTHON_MEMBERSHIP,
                Lang::Rust => RUST_MEMBERSHIP,
                Lang::Go => GO_MEMBERSHIP,
            };
            table
                .contains(&module.text(property))
                .then(|| leading_identifier(module.text(object)).to_string())
        }
        _ => None,
    }
}

fn decision_context(node: Node<'_>) -> bool {
    let mut current = node;
    while let Some(parent) = current.parent() {
        if CONDITIONALS.contains(&parent.kind()) {
            return parent
                .child_by_field_name("condition")
                .is_some_and(|c| Span::of(c).contains(Span::of(node)));
        }
        if RETURNS.contains(&parent.kind()) {
            return true;
        }
        if parent.kind() == RUST_BLOCK
            && parent.parent().is_some_and(|f| f.kind() == RUST_FUNCTION)
            && parent.named_child(parent.named_child_count().saturating_sub(1)) == Some(current)
        {
            return true;
        }
        current = parent;
    }
    false
}

fn public(module: &Module<'_>, function: Node<'_>) -> bool {
    let name = function
        .child_by_field_name("name")
        .map(|n| module.text(n))
        .unwrap_or("");
    match module.lang {
        Lang::Python => {
            module.enclosing_function(function).is_none() && !name.starts_with(PRIVATE_PREFIX)
        }
        Lang::Go => name.chars().next().is_some_and(char::is_uppercase),
        Lang::Rust => function
            .named_children(&mut function.walk())
            .any(|c| c.kind() == RUST_VISIBILITY),
        Lang::JavaScript | Lang::TypeScript => {
            let mut current = function;
            while let Some(parent) = current.parent() {
                if parent.kind() == ECMASCRIPT_EXPORT {
                    return true;
                }
                current = parent;
            }
            let exported = ecmascript_exports(module);
            module
                .top
                .iter()
                .any(|(name, f)| *f == function && exported.contains(name.as_str()))
        }
    }
}

fn ecmascript_exports<'a>(module: &Module<'a>) -> BTreeSet<&'a str> {
    let mut names = BTreeSet::new();
    for &node in &module.all {
        match node.kind() {
            "export_specifier" => {
                if let Some(name) = node.child_by_field_name("name") {
                    names.insert(module.text(name));
                }
            }
            "assignment_expression" => {
                let (Some(left), Some(right)) = (
                    node.child_by_field_name("left"),
                    node.child_by_field_name("right"),
                ) else {
                    continue;
                };
                let target = compact(module.text(left));
                if COMMONJS_EXPORTS.contains(&target.as_str()) && right.kind() == "object" {
                    for item in walk(right) {
                        match item.kind() {
                            "shorthand_property_identifier" => {
                                names.insert(module.text(item));
                            }
                            "pair" => {
                                if let Some(value) = item
                                    .child_by_field_name("value")
                                    .filter(|v| v.kind() == "identifier")
                                {
                                    names.insert(module.text(value));
                                }
                            }
                            _ => {}
                        }
                    }
                } else if let Some((object, property)) = target.rsplit_once('.') {
                    if COMMONJS_EXPORTS.contains(&object) {
                        names
                            .insert(&module.text(left)[module.text(left).len() - property.len()..]);
                    }
                }
            }
            _ => {}
        }
    }
    names
}

fn guarded_by_decision(module: &Module<'_>, write: Node<'_>) -> bool {
    let function = module.enclosing_function(write);
    module.all.iter().any(|g| {
        CONDITIONALS.contains(&g.kind())
            && module.enclosing_function(*g) == function
            && g.start_byte() < write.start_byte()
            && g.child_by_field_name("condition")
                .is_some_and(|c| walk(c).into_iter().any(|n| membership(module, n).is_some()))
            && (g
                .child_by_field_name("consequence")
                .is_some_and(|c| Span::of(c).contains(Span::of(write)))
                || (g.end_byte() <= write.start_byte()
                    && g.child_by_field_name("consequence")
                        .is_some_and(|c| walk(c).iter().any(|n| EARLY_EXITS.contains(&n.kind())))))
    })
}

fn writable_security_state(analysis: &Analysis<'_, '_>, found: &mut Vec<(usize, Finding)>) {
    let project = analysis.project;
    let mut owners: BTreeMap<(usize, String), Option<(usize, Span)>> = BTreeMap::new();
    for (index, module) in project.modules.iter().enumerate() {
        if project.expired() {
            return;
        }
        let Some(module) = module else { continue };
        for name in shared_collections(module) {
            owners.insert((index, name), None);
        }
    }
    let resolve =
        |index: usize, module: &Module<'_>, name: &str, at: Node<'_>| -> Option<(usize, String)> {
            if owners.contains_key(&(index, name.to_string()))
                && !locally_shadowed(module, name, at)
            {
                return Some((index, name.to_string()));
            }
            let import = module.import(name, at)?;
            let symbol = import.symbol.clone()?;
            project
                .resolve_module(index, &import.module)
                .into_iter()
                .find(|t| owners.contains_key(&(*t, symbol.clone())))
                .map(|t| (t, symbol))
        };
    let mut decisions: BTreeMap<(usize, String), (usize, Span)> = BTreeMap::new();
    for (index, module) in project.modules.iter().enumerate() {
        if project.expired() {
            return;
        }
        let Some(module) = module else { continue };
        for &node in &module.all {
            let Some(name) = membership(module, node) else {
                continue;
            };
            if !decision_context(node) {
                continue;
            }
            if let Some(owner) = resolve(index, module, &name, node) {
                decisions.entry(owner).or_insert((index, Span::of(node)));
            }
        }
    }
    for (index, module) in project.modules.iter().enumerate() {
        if project.expired() {
            return;
        }
        let Some(module) = module else { continue };
        let nodes: Vec<_> = module.all.clone();
        for event in analysis.events(index, &nodes) {
            if !matches!(event.op, Op::Grow | Op::Write) {
                continue;
            }
            let Some(&write) = module.all.iter().find(|n| Span::of(**n) == event.range) else {
                continue;
            };
            let Some(owner) = resolve(index, module, &event.target, write) else {
                continue;
            };
            let Some(&decision) = decisions.get(&owner) else {
                continue;
            };
            let Some(function) = module.enclosing_function(write) else {
                continue;
            };
            if !public(module, function) || guarded_by_decision(module, write) {
                continue;
            }
            let names: BTreeSet<&str> = parameters(function)
                .iter()
                .map(|p| module.text(*p))
                .collect();
            let from_caller = walk(write).into_iter().any(|n| {
                n.kind() == "identifier"
                    && names.contains(module.text(n))
                    && module.text(n) != event.target
            });
            if !from_caller {
                continue;
            }
            let rule = format!("{}.{FAMILY}.{DEFECT}", module.source.language);
            let function_name = function
                .child_by_field_name("name")
                .map(|n| module.text(n))
                .unwrap_or("this function");
            let decision_module = project.module(decision.0).unwrap_or(module);
            let evidence = [
                evidence(project, decision.0, decision.1, &rule),
                evidence(project, index, event.range, &rule),
            ]
            .into_iter()
            .flatten()
            .collect();
            found.push((
                index,
                finding(
                    module,
                    WRITABLE_SECURITY_STATE,
                    event.range,
                    Effect::GlobalMutation,
                    format!(
                        "Any caller of public `{function_name}` can add its own value to `{}`, which decides access at {}:{} with no authorization check before the write.",
                        owner.1,
                        decision_module.path().and_then(|p| p.file_name()).and_then(|n| n.to_str()).unwrap_or(""),
                        line(decision_module, decision.1)
                    ),
                    evidence,
                    &[CRITICAL_STATE_CWE],
                ),
            ));
        }
    }
}

pub(crate) fn analyze(
    sources: &[Source<'_>],
    deadline: Option<std::time::Instant>,
) -> Vec<(usize, Finding)> {
    let project = Project::new(sources, deadline);
    if project.expired() {
        return vec![];
    }
    let mut analysis = Analysis {
        project: &project,
        summaries: BTreeMap::new(),
    };
    analysis.summarize();
    let mut found = vec![];
    caller_observes_mutation(&analysis, &mut found);
    stale_bounds_check(&analysis, &mut found);
    writable_security_state(&analysis, &mut found);
    found
}
