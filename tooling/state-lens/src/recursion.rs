use crate::model::{Effect, Evidence, Finding, FindingAssessment, SignalTier, Span};
use crate::project::{arguments, compact, Call, Lang, Module, Project, Source};
use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;
use tree_sitter::Node;

pub(crate) const DEFECT: &str = "stack-overflow";
pub(crate) const MECHANISM: &str = "uncontrolled-recursion";
type Vertex = (usize, Span);

#[derive(Clone)]
struct Edge {
    argument: Argument,
    floor: Option<i64>,
    target: Vertex,
    site: Span,
    reason: &'static str,
    conditional: bool,
    data: Option<Span>,
}

fn callable_name(node: Node<'_>) -> Option<Node<'_>> {
    node.child_by_field_name("name").or_else(|| {
        let mut parent = node.parent()?;
        if parent.kind() == "expression_list" {
            parent = parent.parent()?;
        }
        if matches!(
            parent.kind(),
            "variable_declarator"
                | "let_declaration"
                | "assignment"
                | "assignment_statement"
                | "short_var_declaration"
        ) {
            let name = ["name", "pattern", "left"]
                .into_iter()
                .find_map(|f| parent.child_by_field_name(f))?;
            return if name.kind() == "expression_list" {
                name.named_child(0)
            } else {
                Some(name)
            };
        }
        None
    })
}

fn method_context<'a>(m: &Module<'a>, node: Node<'a>) -> Option<(&'a str, Span)> {
    if m.lang == Lang::Go {
        let receiver = node.child_by_field_name("receiver")?.named_child(0)?;
        let ty = m
            .text(receiver.child_by_field_name("type")?)
            .trim_start_matches('*');
        return Some((ty, Span::of(m.source.root)));
    }
    let mut p = node.parent()?;
    while matches!(p.kind(), "class_body" | "declaration_list" | "block") {
        p = p.parent()?;
    }
    matches!(
        p.kind(),
        "class_definition" | "class_declaration" | "impl_item"
    )
    .then(|| ("", Span::of(p)))
}

fn receiver_method<'a>(
    m: &Module<'a>,
    call: &Call<'a>,
    doc: usize,
    names: &BTreeMap<(usize, String), Vec<Node<'a>>>,
) -> Option<Vertex> {
    let owner = m.enclosing_function(call.at)?;
    let ctx = method_context(m, owner)?;
    let (receiver, method) = call
        .callee
        .split_once('.')
        .or_else(|| call.callee.split_once("::"))?;
    let valid = match m.lang {
        Lang::Go => owner
            .child_by_field_name("receiver")?
            .named_child(0)?
            .child_by_field_name("name")
            .is_some_and(|n| m.text(n) == receiver),
        Lang::Python => crate::project::parameters(owner)
            .first()
            .is_some_and(|n| m.text(*n) == receiver),
        Lang::Rust => matches!(receiver, "self" | "Self"),
        _ => receiver == "this",
    };
    if !valid {
        return None;
    }
    let mut candidates = names
        .get(&(doc, method.into()))?
        .iter()
        .filter(|n| method_context(m, **n) == Some(ctx));
    let method = *candidates.next()?;
    candidates.next().is_none().then(|| (doc, Span::of(method)))
}

fn resolve<'a>(
    project: &Project<'a>,
    doc: usize,
    call: &Call<'a>,
    names: &BTreeMap<(usize, String), Vec<Node<'a>>>,
) -> Option<Vertex> {
    let m = project.module(doc)?;
    if let Some(method) = receiver_method(m, call, doc, names) {
        return Some(method);
    }
    if let Some(candidates) = names.get(&(doc, call.callee.clone())) {
        let scope = Span::of(call.at);
        let mut visible: Vec<_> = candidates
            .iter()
            .filter(|n| m.scope_of(**n).contains(scope) && method_context(m, **n).is_none())
            .collect();
        visible.sort_by_key(|n| m.scope_of(**n).len());
        let n = **visible.first()?;
        let outer = m.scope_of(n);
        if visible
            .get(1)
            .is_some_and(|other| m.scope_of(**other) == outer)
        {
            return None;
        }
        if m.bindings.iter().any(|(name, scope, start)| {
            name == &call.callee
                && outer.contains(*scope)
                && scope.contains(Span::of(call.at))
                && *start != callable_name(n).unwrap().start_byte()
                && (*scope != outer || m.lang != Lang::Go)
        }) {
            return None;
        }
        return Some((doc, Span::of(n)));
    }
    project
        .resolve_call(doc, call)
        .map(|(i, n)| (i, Span::of(n)))
}

fn ancestor_before<'a>(mut n: Node<'a>, stop: Node<'a>, kinds: &[&str]) -> Option<Node<'a>> {
    while n != stop {
        if kinds.contains(&n.kind()) {
            return Some(n);
        }
        n = n.parent()?;
    }
    None
}

fn back_references<'a>(m: &Module<'a>) -> BTreeMap<&'a str, Span> {
    let mut refs = BTreeMap::new();
    if !m.lang.ecmascript() && m.lang != Lang::Python {
        return refs;
    }
    for &n in &m.all {
        if !matches!(n.kind(), "assignment_expression" | "assignment") {
            continue;
        }
        let (Some(l), Some(r)) = (
            n.child_by_field_name("left"),
            n.child_by_field_name("right"),
        ) else {
            continue;
        };
        if r.kind() != "identifier" || l.kind() == "identifier" {
            continue;
        }
        let mut base = l;
        loop {
            if let Some(next) = ["object", "value"]
                .into_iter()
                .find_map(|k| base.child_by_field_name(k))
            {
                base = next
            } else if matches!(base.kind(), "parenthesized_expression" | "as_expression") {
                let Some(next) = base.named_child(0) else {
                    break;
                };
                base = next;
            } else {
                break;
            }
        }
        if m.text(base) == m.text(r) {
            refs.insert(m.text(r), Span::of(n));
        }
    }
    refs
}

fn event_handlers(m: &Module<'_>) -> BTreeMap<(String, String), Vec<Span>> {
    let mut handlers = BTreeMap::new();
    if !m.lang.ecmascript() {
        return handlers;
    }
    let mut emitters = BTreeSet::new();
    for &decl in &m.all {
        if decl.kind() != "variable_declarator" {
            continue;
        }
        let (Some(name), Some(value)) = (
            decl.child_by_field_name("name"),
            decl.child_by_field_name("value"),
        ) else {
            continue;
        };
        if value.kind() != "new_expression" {
            continue;
        }
        let Some(constructor) = value.child_by_field_name("constructor") else {
            continue;
        };
        if m.import(m.text(constructor), constructor).is_some_and(|i| {
            matches!(i.module.as_str(), "node:events" | "events")
                && i.symbol.as_deref() == Some("EventEmitter")
        }) && m
            .bindings
            .iter()
            .filter(|(s, _, _)| s == m.text(name))
            .count()
            == 1
        {
            emitters.insert(m.text(name));
        }
    }
    for &n in &m.all {
        if !m.lang.calls().contains(&n.kind()) || m.enclosing_function(n).is_some() {
            continue;
        }
        let Some(receiver) = n
            .child_by_field_name("function")
            .and_then(|f| m.text(f).strip_suffix(".on"))
        else {
            continue;
        };
        if !emitters.contains(receiver) {
            continue;
        }
        let args = arguments(n);
        if let [event, handler] = args.as_slice() {
            if let Some(event) = crate::project::literal(*event, m.source.text) {
                if m.lang.functions().contains(&handler.kind()) {
                    handlers
                        .entry((receiver.into(), event))
                        .or_insert_with(Vec::new)
                        .push(Span::of(*handler));
                }
            }
        }
    }
    handlers
}

fn traversal_guard(
    m: &Module<'_>,
    owner: Node<'_>,
    site: Node<'_>,
    nodes: &[Node<'_>],
    guards: &[&Node<'_>],
) -> bool {
    let Some(param) = crate::project::parameters(owner)
        .first()
        .map(|n| m.text(*n))
    else {
        return false;
    };
    let dominates = |n: Node<'_>| {
        let Some(mut parent) = n.parent() else {
            return false;
        };
        if parent.kind() == "expression_statement" {
            let Some(block) = parent.parent() else {
                return false;
            };
            parent = block;
        }
        matches!(
            parent.kind(),
            "statement_block" | "block" | "statement_list"
        ) && Span::of(parent).contains(Span::of(site))
    };
    guards.iter().any(|branch| {
        if !dominates(**branch) {
            return false;
        }
        let Some(condition) = branch.child_by_field_name("condition") else {
            return false;
        };
        let Some(block) = branch.child_by_field_name("consequence") else {
            return false;
        };
        if !compact(m.text(block))
            .trim_start_matches('{')
            .starts_with("return")
        {
            return false;
        }
        let condition = compact(m.text(condition));
        let condition = condition.trim_start_matches('(').trim_end_matches(')');
        if m.lang == Lang::Go {
            let suffix = format!("[{param}]");
            let Some(table) = condition.strip_suffix(&suffix) else {
                return false;
            };
            if m.bindings
                .iter()
                .any(|(name, scope, _)| name == table && *scope == Span::of(owner))
            {
                return false;
            }
            return nodes.iter().any(|n| {
                dominates(*n)
                    && n.start_byte() >= branch.end_byte()
                    && n.end_byte() <= site.start_byte()
                    && compact(m.text(*n)) == format!("{table}[{param}]=true")
            });
        }
        let suffix = format!(".has({param}");
        let Some(table) = condition.strip_suffix(&suffix) else {
            return false;
        };
        let params = crate::project::parameters(owner);
        let carried = params
            .iter()
            .position(|p| m.text(*p) == table)
            .and_then(|i| arguments(site).get(i).copied())
            .is_some_and(|a| m.text(a) == table);
        carried
            && nodes.iter().any(|n| {
                dominates(*n)
                    && n.start_byte() >= branch.end_byte()
                    && n.end_byte() <= site.start_byte()
                    && n.kind() == "call_expression"
                    && n.child_by_field_name("function")
                        .is_some_and(|f| m.text(f) == format!("{table}.set"))
                    && arguments(*n).first().is_some_and(|a| m.text(*a) == param)
            })
    })
}

#[derive(Clone, Copy)]
enum Argument {
    Constant(i64),
    Offset(i64),
    Unknown,
}

fn argument(m: &Module<'_>, owner: Node<'_>, site: Node<'_>) -> Argument {
    let Some(arg) = arguments(site).first().copied() else {
        return Argument::Unknown;
    };
    let value = compact(m.text(arg));
    if let Ok(n) = value.parse() {
        return Argument::Constant(n);
    }
    let Some(param) = crate::project::parameters(owner).first().copied() else {
        return Argument::Unknown;
    };
    let Some(change) = value.strip_prefix(m.text(param)) else {
        return Argument::Unknown;
    };
    if change.is_empty() {
        return Argument::Offset(0);
    }
    if change.starts_with(['+', '-']) {
        if let Ok(n) = change.parse() {
            return Argument::Offset(n);
        }
    }
    Argument::Unknown
}

fn budget_repeats(edges: &[&Edge]) -> bool {
    if !edges.iter().any(|e| e.floor.is_some()) {
        return true;
    }
    if let Some(index) = edges
        .iter()
        .position(|e| matches!(e.argument, Argument::Constant(_)))
    {
        let Argument::Constant(mut value) = edges[index].argument else {
            unreachable!()
        };
        for i in 1..=edges.len() {
            let edge = edges[(index + i) % edges.len()];
            if edge.floor.is_some_and(|floor| value <= floor) {
                return false;
            }
            match edge.argument {
                Argument::Constant(n) => value = n,
                Argument::Offset(n) => {
                    let Some(next) = value.checked_add(n) else {
                        return false;
                    };
                    value = next;
                }
                Argument::Unknown => return false,
            }
        }
        return true;
    }
    edges
        .iter()
        .try_fold(0i64, |sum, e| match e.argument {
            Argument::Offset(n) => sum.checked_add(n),
            _ => None,
        })
        .is_some_and(|sum| sum >= 0)
}

fn budget_floor(
    m: &Module<'_>,
    owner: Node<'_>,
    site: Node<'_>,
    nodes: &[Node<'_>],
) -> Option<i64> {
    let param = *crate::project::parameters(owner).first()?;
    let mut branches = nodes.iter().filter(|n| {
        matches!(n.kind(), "if_statement" | "if_expression") && n.start_byte() < site.start_byte()
    });
    let guard = *branches.next()?;
    if branches.next().is_some() || guard.end_byte() > site.start_byte() {
        return None;
    }
    let condition = compact(m.text(guard.child_by_field_name("condition")?));
    let limit = condition
        .trim_matches(['(', ')'])
        .strip_prefix(m.text(param))?
        .strip_prefix("<=")?
        .parse()
        .ok()?;
    let exit = compact(m.text(guard.child_by_field_name("consequence")?));
    if !exit.trim_start_matches('{').starts_with("return") {
        return None;
    }
    Some(limit)
}

fn classify(
    m: &Module<'_>,
    owner: Node<'_>,
    site: Node<'_>,
    nodes: &[Node<'_>],
    backref: bool,
    mapped: bool,
) -> Option<(&'static str, bool)> {
    let body = owner.child_by_field_name("body")?;
    let mut current = site;
    while current != owner {
        if matches!(
            current.kind(),
            "go_statement"
                | "defer_statement"
                | "await_expression"
                | "boolean_operator"
                | "conditional_expression"
                | "ternary_expression"
                | "generator_expression"
        ) {
            return None;
        }
        if current.kind() == "binary_expression"
            && current
                .child_by_field_name("operator")
                .is_some_and(|o| matches!(m.text(o), "&&" | "||" | "??"))
        {
            return None;
        }
        current = current.parent()?;
    }
    if owner.kind().starts_with("generator_")
        || m.text(owner).trim_start().starts_with("async ")
        || nodes
            .iter()
            .any(|n| matches!(n.kind(), "yield" | "yield_expression"))
    {
        return None;
    }
    if mapped
        && !nodes
            .iter()
            .any(|n| matches!(n.kind(), "if_expression" | "match_expression"))
    {
        return Some((
            "A consumed iterator recursively visits shared children.",
            true,
        ));
    }
    if mapped {
        return None;
    }
    let guarded = nodes
        .iter()
        .filter(|n| {
            n.start_byte() < site.start_byte()
                && matches!(n.kind(), "if_statement" | "if_expression")
        })
        .collect::<Vec<_>>();
    if let Some(loop_node) = ancestor_before(site, body, &["for_in_statement", "for_statement"]) {
        let param = *crate::project::parameters(owner).first()?;
        let recursive_arg = *arguments(site).first()?;
        let clause = if m.lang == Lang::Go {
            loop_node.named_child(0)?
        } else {
            loop_node
        };
        let variables = clause.child_by_field_name("left")?;
        let collection = clause.child_by_field_name("right")?;
        let child = variables.named_child(1)?;
        let traversal = backref
            && m.text(recursive_arg) == m.text(child)
            && if m.lang.ecmascript() {
                collection
                    .child_by_field_name("function")
                    .is_some_and(|n| m.text(n) == "Object.entries")
                    && arguments(collection)
                        .first()
                        .is_some_and(|n| m.text(*n) == m.text(param))
            } else {
                m.lang == Lang::Go
                    && collection
                        .child_by_field_name("index")
                        .is_some_and(|n| m.text(n) == m.text(param))
            };
        if !traversal {
            return None;
        }
        if traversal_guard(m, owner, site, nodes, &guarded) {
            return None;
        }
        return Some((
            "The traversal can revisit an active node before unwinding.",
            true,
        ));
    }
    if let Some(branch) = ancestor_before(site, body, &["if_statement", "if_expression"]) {
        let condition = compact(m.text(branch.child_by_field_name("condition")?));
        if let Some(param) = crate::project::parameters(owner).first() {
            let param = m.text(*param);
            let comparison = condition.trim_matches(['(', ')']);
            let same_value = comparison
                .strip_prefix(param)
                .and_then(|op| op.strip_prefix("===").or_else(|| op.strip_prefix("==")))
                .is_some_and(|rhs| rhs.parse::<i64>().is_ok());
            if same_value
                && arguments(site)
                    .first()
                    .is_some_and(|arg| m.text(*arg) == param)
                && callable_name(owner).is_some_and(|name| {
                    site.child_by_field_name("function")
                        .is_some_and(|callee| m.text(callee) == m.text(name))
                })
                && branch
                    .child_by_field_name("consequence")
                    .is_some_and(|body| Span::of(body).contains(Span::of(site)))
            {
                return Some((
                    "The recursive call preserves the value that selects this branch.",
                    true,
                ));
            }
        }
        if m.lang == Lang::Go
            && condition.ends_with("!=nil")
            && arguments(site).is_empty()
            && guarded.len() == 1
        {
            return Some((
                "The same failure can trigger another recursive retry without an attempt budget.",
                true,
            ));
        }
        return None;
    }
    if budget_floor(m, owner, site, nodes).is_some() {
        return Some((
            "The recursive cycle can repeat without consuming its remaining budget.",
            true,
        ));
    }
    if !guarded.is_empty()
        || nodes.iter().any(|n| {
            n.start_byte() < site.start_byte()
                && n.end_byte() <= site.start_byte()
                && matches!(
                    n.kind(),
                    "return_statement"
                        | "return_expression"
                        | "throw_statement"
                        | "raise_statement"
                        | "await_expression"
                )
        })
    {
        return None;
    }
    if ancestor_before(
        site,
        body,
        &[
            "switch_case",
            "match_arm",
            "case_clause",
            "while_statement",
            "loop_expression",
            "except_clause",
            "catch_clause",
        ],
    )
    .is_some()
    {
        return None;
    }
    if arguments(site).iter().any(|a| {
        matches!(
            a.kind(),
            "member_expression"
                | "subscript"
                | "subscript_expression"
                | "index_expression"
                | "attribute"
                | "field_expression"
                | "selector_expression"
        )
    }) {
        return backref.then_some((
            "The recursive traversal can follow the input's back-reference.",
            true,
        ));
    }
    Some((
        "The resolved call re-enters an active function without a terminating branch on this path.",
        false,
    ))
}

fn components(
    graph: &BTreeMap<Vertex, Vec<Edge>>,
    project: &Project<'_>,
) -> BTreeMap<Vertex, Vertex> {
    let mut reverse: BTreeMap<Vertex, Vec<Vertex>> = BTreeMap::new();
    let mut seen = BTreeSet::new();
    let mut finish = Vec::new();
    for &root in graph.keys() {
        if !seen.insert(root) {
            continue;
        }
        let mut stack = vec![(root, 0)];
        while let Some((v, i)) = stack.last_mut() {
            if project.expired() {
                return BTreeMap::new();
            }
            if let Some(edge) = graph.get(v).and_then(|edges| edges.get(*i)) {
                *i += 1;
                reverse.entry(edge.target).or_default().push(*v);
                if seen.insert(edge.target) {
                    stack.push((edge.target, 0))
                }
            } else {
                finish.push(*v);
                stack.pop();
            }
        }
    }
    let mut ids = BTreeMap::new();
    for root in finish.into_iter().rev() {
        if ids.contains_key(&root) {
            continue;
        }
        let mut stack = vec![root];
        ids.insert(root, root);
        while let Some(v) = stack.pop() {
            if project.expired() {
                return BTreeMap::new();
            }
            for &prev in reverse.get(&v).into_iter().flatten() {
                if let std::collections::btree_map::Entry::Vacant(entry) = ids.entry(prev) {
                    entry.insert(root);
                    stack.push(prev);
                }
            }
        }
    }
    ids
}

fn cyclic_go_maps(m: &Module<'_>) -> BTreeMap<String, Span> {
    let mut result = BTreeMap::new();
    if m.lang != Lang::Go {
        return result;
    }
    for &decl in &m.all {
        if decl.kind() != "var_spec" {
            continue;
        }
        let (Some(name), Some(values)) = (
            decl.child_by_field_name("name"),
            decl.child_by_field_name("value"),
        ) else {
            continue;
        };
        let Some(literal) = values.named_child(0) else {
            continue;
        };
        let Some(body) = literal.child_by_field_name("body") else {
            continue;
        };
        let mut edges: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut degree: BTreeMap<String, usize> = BTreeMap::new();
        for entry in body.named_children(&mut body.walk()) {
            let (Some(k), Some(v)) = (
                entry.child_by_field_name("key"),
                entry.child_by_field_name("value"),
            ) else {
                continue;
            };
            let Some(key) = k
                .named_child(0)
                .and_then(|n| crate::project::literal(n, m.source.text))
            else {
                continue;
            };
            degree.entry(key.clone()).or_default();
            for child in crate::project::walk(v) {
                if let Some(dest) = crate::project::literal(child, m.source.text) {
                    *degree.entry(dest.clone()).or_default() += 1;
                    edges.entry(key.clone()).or_default().push(dest);
                }
            }
        }
        let mut pending: Vec<_> = degree
            .iter()
            .filter(|(_, n)| **n == 0)
            .map(|(k, _)| k.clone())
            .collect();
        let mut count = 0;
        while let Some(key) = pending.pop() {
            count += 1;
            for dep in edges.get(&key).into_iter().flatten() {
                let d = degree.get_mut(dep).unwrap();
                *d -= 1;
                if *d == 0 {
                    pending.push(dep.clone());
                }
            }
        }
        if count < degree.len() {
            result.insert(m.text(name).into(), Span::of(body));
        }
    }
    result
}

pub(crate) fn analyze(sources: &[Source<'_>], deadline: Option<Instant>) -> Vec<(usize, Finding)> {
    let project = Project::new(sources, deadline);
    let mut names = BTreeMap::new();
    for (doc, m) in project.modules.iter().enumerate() {
        let Some(m) = m else { continue };
        for span in m.source.recursion_callables {
            if let Some(n) = m
                .source
                .root
                .named_descendant_for_byte_range(span.start, span.end)
            {
                if let Some(name) = callable_name(n) {
                    names
                        .entry((doc, m.text(name).to_owned()))
                        .or_insert_with(Vec::new)
                        .push(n);
                }
            }
        }
    }
    let mut graph: BTreeMap<Vertex, Vec<Edge>> = BTreeMap::new();
    for (doc, m) in project.modules.iter().enumerate() {
        let Some(m) = m else { continue };
        let backrefs = back_references(m);
        let mut cyclic_inputs = BTreeMap::new();
        if !backrefs.is_empty() {
            for &n in &m.all {
                if !m.lang.calls().contains(&n.kind()) {
                    continue;
                }
                let Some(arg) = arguments(n).first().copied() else {
                    continue;
                };
                if let Some(span) = backrefs.get(m.text(arg)) {
                    if let Some(call) = m.calls_in(&[n]).pop() {
                        if let Some(target) = resolve(&project, doc, &call, &names) {
                            cyclic_inputs.insert(target, *span);
                        }
                    }
                }
            }
        }
        let adjacency = cyclic_go_maps(m);
        let handlers = event_handlers(m);
        let mut locals = BTreeMap::new();
        for &span in m.source.recursion_sites {
            if project.expired() {
                return vec![];
            }
            let Some(site) = m
                .source
                .root
                .named_descendant_for_byte_range(span.start, span.end)
            else {
                continue;
            };
            let Some(owner) = m.enclosing_function(site) else {
                continue;
            };
            let Some(mut call) = m.calls_in(&[site]).pop() else {
                continue;
            };
            let mapped = m.lang == Lang::Rust
                && call.callee.ends_with(".iter().map")
                && owner
                    .child_by_field_name("parameters")
                    .is_some_and(|params| {
                        let ty = compact(m.text(params));
                        ty.contains("Rc<") || ty.contains("Arc<")
                    })
                && crate::project::parameters(owner)
                    .first()
                    .is_some_and(|param| call.callee.starts_with(&format!("{}.", m.text(*param))))
                && site
                    .parent()
                    .and_then(|field| field.parent())
                    .and_then(|parent| {
                        if parent.kind() == "generic_function" {
                            parent.parent()
                        } else {
                            Some(parent)
                        }
                    })
                    .is_some_and(|consumer| {
                        let callee = consumer.child_by_field_name("function");
                        consumer.kind() == "call_expression"
                            && callee.is_some_and(|f| {
                                m.text(f).strip_prefix(m.text(site)).is_some_and(|suffix| {
                                    [".sum", ".count", ".collect", ".for_each"]
                                        .iter()
                                        .any(|name| {
                                            suffix == *name
                                                || suffix.starts_with(&format!("{name}::"))
                                        })
                                })
                            })
                    });
            if mapped {
                let Some(&callback) = call.args.first() else {
                    continue;
                };
                call.at = callback;
                call.callee = m.text(callback).into();
            }
            let mut targets = Vec::new();
            if let Some(receiver) = call.callee.strip_suffix(".emit") {
                if let Some(event) = call
                    .args
                    .first()
                    .and_then(|n| crate::project::literal(*n, m.source.text))
                {
                    if let Some(list) = handlers.get(&(receiver.into(), event)) {
                        targets.extend(list.iter().map(|s| (doc, *s)));
                    }
                }
            }
            if let Some(target) = resolve(&project, doc, &call, &names) {
                targets.push(target);
            }
            if targets.is_empty() {
                continue;
            }
            let nodes = locals.entry(Span::of(owner)).or_insert_with(|| {
                m.scope_nodes(owner, true)
                    .into_iter()
                    .filter(|n| m.enclosing_function(*n) == Some(owner))
                    .collect::<Vec<_>>()
            });
            let data = if m.lang == Lang::Go {
                ancestor_before(site, owner, &["for_statement"])
                    .and_then(|n| n.named_child(0))
                    .and_then(|n| n.child_by_field_name("right"))
                    .and_then(|n| n.child_by_field_name("operand"))
                    .and_then(|n| adjacency.get(m.text(n)).copied())
            } else {
                cyclic_inputs.get(&(doc, Span::of(owner))).copied()
            };
            if let Some((reason, conditional)) =
                classify(m, owner, site, nodes, data.is_some(), mapped)
            {
                for target in targets {
                    graph.entry((doc, Span::of(owner))).or_default().push(Edge {
                        target,
                        floor: budget_floor(m, owner, site, nodes),
                        argument: argument(m, owner, site),
                        site: span,
                        reason,
                        conditional,
                        data,
                    });
                }
            }
        }
    }
    let components = components(&graph, &project);
    let mut reported = BTreeSet::new();
    let mut found = vec![];
    let mut state = BTreeMap::new();
    let mut roots: Vec<_> = graph.keys().copied().collect();
    roots.sort_by_key(|(d, s)| (sources[*d].uri, *s));
    for root in roots {
        if state.contains_key(&root) {
            continue;
        }
        let mut stack = vec![(root, 0)];
        state.insert(root, Some(0));
        while let Some((v, index)) = stack.last_mut() {
            if project.expired() {
                return vec![];
            }
            let Some(edge) = graph.get(v).and_then(|edges| edges.get(*index)) else {
                state.insert(*v, None);
                stack.pop();
                continue;
            };
            *index += 1;
            match state.get(&edge.target) {
                None => {
                    state.insert(edge.target, Some(stack.len()));
                    stack.push((edge.target, 0));
                }
                Some(None) => {}
                Some(Some(start)) => {
                    if reported.contains(&components[&edge.target]) {
                        continue;
                    }
                    let mut path = vec![];
                    let mut reasons = vec![];
                    let mut evidence = vec![];
                    for ((doc, owner), idx) in &stack[*start..] {
                        let e = &graph[&(*doc, *owner)][idx - 1];
                        reasons.push(e);
                        if let Some(range) = e.data {
                            evidence.push(Evidence {
                                uri: sources[*doc].uri.into(),
                                range,
                                rule_id: format!(
                                    "{}.shared-state.{DEFECT}",
                                    sources[*doc].language
                                ),
                            });
                        }
                        path.push(Evidence {
                            uri: sources[*doc].uri.into(),
                            range: e.site,
                            rule_id: format!("{}.shared-state.{DEFECT}", sources[*doc].language),
                        });
                    }
                    if !budget_repeats(&reasons) {
                        continue;
                    }
                    reported.insert(components[&edge.target]);
                    let ((doc, owner_span), _) = *stack.last().unwrap();
                    let witness = reasons.iter().find(|e| e.conditional);
                    evidence.extend_from_slice(&path);
                    found.push((
                        doc,
                        Finding {
                            tier: SignalTier::LocalSignal,
                            assessment: if witness.is_some() {
                                FindingAssessment::Candidate
                            } else {
                                FindingAssessment::Misuse
                            },
                            shared_state: None,
                            state_trace: None,
                            division_risk: None,
                            rule_id: path.last().unwrap().rule_id.clone(),
                            family: "shared-state".into(),
                            compound: None,
                            defect: DEFECT.into(),
                            mechanism: Some(MECHANISM.into()),
                            blast_radius: vec![],
                            trigger: edge.site,
                            function: Some(owner_span),
                            effect: Effect::StructuralSignal,
                            origin: "direct".into(),
                            resolution: MECHANISM.into(),
                            explanation: format!(
                                "{} Repeated calls may exhaust the stack.",
                                witness.map_or(edge.reason, |e| e.reason)
                            ),
                            evidence,
                            related_cwes: crate::analysis::related_cwes(
                                &path.last().unwrap().rule_id,
                            ),
                            call_path: path,
                        },
                    ));
                }
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deep_graph_uses_bounded_call_stack() {
        const VERTICES: usize = 20_000;
        let vertex = |i| {
            (
                0,
                Span {
                    start: i,
                    end: i + 1,
                },
            )
        };
        let edge = |target| Edge {
            target,
            site: target.1,
            data: None,
            reason: "test",
            conditional: false,
            argument: Argument::Unknown,
            floor: None,
        };
        let mut graph: BTreeMap<_, _> = (0..VERTICES - 1)
            .map(|i| (vertex(i), vec![edge(vertex(i + 1))]))
            .collect();
        let project = Project::new(&[], None);
        let isolated = components(&graph, &project);
        assert_eq!(isolated.values().collect::<BTreeSet<_>>().len(), VERTICES);
        graph.insert(vertex(VERTICES - 1), vec![edge(vertex(0))]);
        let cycle = components(&graph, &project);
        assert_eq!(cycle.len(), VERTICES);
        assert_eq!(cycle.values().collect::<BTreeSet<_>>().len(), 1);
    }
}
