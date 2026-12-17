use crate::model::{Effect, Evidence, Finding, FindingAssessment, SignalTier, Span};
use crate::project::{
    arguments, compact, literal, parameters, walk, Lang, Module, Project, Source,
};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::time::Instant;
use tree_sitter::Node;

pub(crate) const DEFECT: &str = "resource-leaks";
pub(crate) const UNREMOVED_LISTENER: &str = "unremoved-listener";
pub(crate) const UNCLEARED_TIMER: &str = "uncleared-timer";
pub(crate) const UNCLOSED_HANDLE_ON_ERROR: &str = "unclosed-handle-on-error";
pub(crate) const DEFERRED_CLOSE_IN_LOOP: &str = "deferred-close-in-loop";
pub(crate) const FORGOTTEN_DROP_GUARD: &str = "forgotten-drop-guard";
pub(crate) const RC_REFERENCE_CYCLE: &str = "rc-reference-cycle";

const CWES_LEAK: &[&str] = &["CWE-404", "CWE-772", "CWE-775"];
const CWES_MEMORY: &[&str] = &["CWE-401", "CWE-404", "CWE-459"];

pub(crate) fn analyze(sources: &[Source<'_>], deadline: Option<Instant>) -> Vec<(usize, Finding)> {
    let project = Project::new(sources, deadline);
    let mut out = Vec::new();
    let mut seen: HashSet<(usize, &'static str, Span)> = HashSet::new();

    for (doc_idx, m) in project.modules.iter().enumerate() {
        if deadline.is_some_and(|end| Instant::now() >= end) {
            break;
        }
        let Some(m) = m else {
            continue;
        };
        if m.source.resource_sites.is_empty() {
            continue;
        }
        let mut emit = |mechanism: &'static str,
                        trigger: Span,
                        function: Option<Span>,
                        assessment: FindingAssessment,
                        explanation: String,
                        evidence_spans: Vec<Span>,
                        cwes: &[&str]| {
            if !seen.insert((doc_idx, mechanism, trigger)) {
                return;
            }
            let rule_id = format!("{}.shared-state.{DEFECT}", m.source.language);
            let mut dedup_spans = Vec::new();
            for s in std::iter::once(trigger).chain(evidence_spans) {
                if !dedup_spans.contains(&s) {
                    dedup_spans.push(s);
                }
            }
            let evidence = dedup_spans
                .into_iter()
                .map(|range| Evidence {
                    uri: m.source.uri.into(),
                    range,
                    rule_id: rule_id.clone(),
                })
                .collect();
            let mut finding = Finding {
                tier: SignalTier::CompoundOrConfirmed,
                assessment,
                shared_state: None,
                state_trace: None,
                division_risk: None,
                rule_id,
                family: "shared-state".into(),
                compound: None,
                blast_radius: vec![],
                mechanism: Some(mechanism.into()),
                defect: DEFECT.into(),
                trigger,
                function,
                effect: Effect::ResourceAccess,
                origin: "direct".into(),
                resolution: mechanism.into(),
                explanation,
                evidence,
                call_path: vec![],
                related_cwes: cwes.iter().map(|s| (*s).to_string()).collect(),
            };
            finding.tier = crate::rules::classify_tier(&finding);
            out.push((doc_idx, finding));
        };

        match m.lang {
            Lang::JavaScript | Lang::TypeScript => analyze_ecmascript(m, &mut emit),
            Lang::Go => analyze_go(m, &mut emit),
            Lang::Python => analyze_python(&project, doc_idx, m, &mut emit),
            Lang::Rust => analyze_rust(m, &mut emit),
        }
    }

    out
}

fn unwrap_ts_expr<'a>(mut node: Node<'a>) -> Node<'a> {
    loop {
        match node.kind() {
            "parenthesized_expression" | "non_null_expression" => {
                if let Some(inner) = node.named_child(0) {
                    node = inner;
                    continue;
                }
            }
            "as_expression" | "satisfies_expression" => {
                if let Some(inner) = node.named_child(0) {
                    node = inner;
                    continue;
                }
            }
            "type_assertion" => {
                if let Some(inner) = node.named_child(1).or_else(|| node.named_child(0)) {
                    node = inner;
                    continue;
                }
            }
            _ => {}
        }
        return node;
    }
}

fn unwrap_value<'a>(mut node: Node<'a>) -> Node<'a> {
    loop {
        node = unwrap_ts_expr(node);
        if matches!(node.kind(), "await_expression" | "try_expression") {
            if let Some(inner) = node.named_child(0) {
                node = inner;
                continue;
            }
        }
        return node;
    }
}

fn resolve_alias(aliases: &HashMap<String, String>, name: &str) -> String {
    let mut cur = name.to_string();
    let mut visited = HashSet::new();
    while visited.insert(cur.clone()) {
        if let Some(next) = aliases.get(&cur) {
            cur = next.clone();
        } else {
            break;
        }
    }
    cur
}

fn collect_local_aliases(m: &Module<'_>, scope_nodes: &[Node<'_>]) -> HashMap<String, String> {
    let mut aliases = HashMap::new();
    for &n in scope_nodes {
        match n.kind() {
            "variable_declarator" | "let_declaration" => {
                if let (Some(lhs), Some(rhs)) = (
                    n.child_by_field_name("name")
                        .or_else(|| n.child_by_field_name("pattern")),
                    n.child_by_field_name("value"),
                ) {
                    let rhs = unwrap_ts_expr(rhs);
                    if lhs.kind() == "identifier" && rhs.kind() == "identifier" {
                        aliases.insert(m.text(lhs).to_string(), m.text(rhs).to_string());
                    }
                }
            }
            "assignment"
            | "assignment_expression"
            | "short_var_declaration"
            | "assignment_statement" => {
                if let (Some(lhs), Some(rhs)) = (
                    n.child_by_field_name("left"),
                    n.child_by_field_name("right"),
                ) {
                    let l = if lhs.kind() == "expression_list" && lhs.named_child_count() == 1 {
                        lhs.named_child(0).unwrap()
                    } else {
                        lhs
                    };
                    let r = if rhs.kind() == "expression_list" && rhs.named_child_count() == 1 {
                        rhs.named_child(0).unwrap()
                    } else {
                        rhs
                    };
                    let r = unwrap_ts_expr(r);
                    if l.kind() == "identifier" && r.kind() == "identifier" {
                        aliases.insert(m.text(l).to_string(), m.text(r).to_string());
                    }
                }
            }
            _ => {}
        }
    }
    aliases
}

fn function_name(m: &Module<'_>, func: Node<'_>) -> String {
    if let Some(name) = func.child_by_field_name("name") {
        return m.text(name).to_string();
    }
    if let Some(parent) = func.parent() {
        if matches!(
            parent.kind(),
            "variable_declarator" | "assignment" | "assignment_expression"
        ) {
            if let Some(lhs) = parent
                .child_by_field_name("name")
                .or_else(|| parent.child_by_field_name("left"))
            {
                return m.text(lhs).to_string();
            }
        }
    }
    "<anonymous>".to_string()
}

fn own_body_nodes<'a>(m: &Module<'a>, func: Node<'a>) -> Vec<Node<'a>> {
    let Some(body) = func.child_by_field_name("body") else {
        return vec![];
    };
    let mut out = vec![];
    let mut stack = vec![body];
    while let Some(n) = stack.pop() {
        if n != body && m.lang.functions().contains(&n.kind()) {
            out.push(n);
            continue;
        }
        out.push(n);
        let children: Vec<_> = n.named_children(&mut n.walk()).collect();
        stack.extend(children.into_iter().rev());
    }
    out
}

fn nearest_ancestor<'a>(mut node: Node<'a>, stop: Node<'a>, kinds: &[&str]) -> Option<Node<'a>> {
    while node != stop {
        if kinds.contains(&node.kind()) {
            return Some(node);
        }
        node = node.parent()?;
    }
    None
}

fn is_direct_return_expr(
    m: &Module<'_>,
    expr: Node<'_>,
    aliases: &HashMap<String, String>,
    target: &str,
) -> bool {
    let u = unwrap_ts_expr(expr);
    if u.kind() == "identifier" {
        return resolve_alias(aliases, m.text(u)) == target;
    }
    if u.kind() == "expression_list" {
        return u
            .named_children(&mut u.walk())
            .any(|c| is_direct_return_expr(m, c, aliases, target));
    }
    if u.kind() == "call_expression" {
        if let Some(callee) = u.child_by_field_name("function") {
            if matches!(compact(m.text(callee)).as_str(), "Some" | "Ok") {
                return arguments(u)
                    .into_iter()
                    .any(|a| is_direct_return_expr(m, a, aliases, target));
            }
        }
    }
    false
}

fn is_returned_binding(
    m: &Module<'_>,
    nodes: &[Node<'_>],
    aliases: &HashMap<String, String>,
    target: &str,
) -> bool {
    for &n in nodes {
        if matches!(n.kind(), "return_statement" | "return_expression") {
            let mut cursor = n.walk();
            for child in n.named_children(&mut cursor) {
                if is_direct_return_expr(m, child, aliases, target) {
                    return true;
                }
            }
        }
    }
    false
}

fn passed_to_unresolved_call(
    m: &Module<'_>,
    nodes: &[Node<'_>],
    aliases: &HashMap<String, String>,
    target: &str,
    known_safe_callees: &[&str],
) -> bool {
    for &n in nodes {
        if !m.lang.calls().contains(&n.kind()) {
            continue;
        }
        let Some(callee) = n.child_by_field_name("function") else {
            continue;
        };
        let callee_text = compact(m.text(callee));
        let method_part = callee_text
            .rsplit_once('.')
            .or_else(|| callee_text.rsplit_once("::"))
            .map(|(_, m)| m)
            .unwrap_or(&callee_text);
        if known_safe_callees.contains(&method_part)
            || known_safe_callees.contains(&callee_text.as_str())
        {
            continue;
        }
        // Skip method calls where target is the receiver itself (e.g. file.readFile())
        if let Some((recv, _)) = callee_text.split_once('.') {
            if resolve_alias(aliases, recv) == target {
                continue;
            }
        }
        for arg in arguments(n) {
            let u = unwrap_ts_expr(arg);
            if u.kind() == "identifier" && resolve_alias(aliases, m.text(u)) == target {
                // If it's a local top-level function, it's resolved rather than unresolved
                if !m.top.contains_key(&callee_text) {
                    return true;
                }
            }
        }
    }
    false
}

// ============================================================================
// JavaScript & TypeScript
// ============================================================================

#[derive(Clone, PartialEq, Eq, Debug)]
enum CallbackId {
    Binding(Span),
    Inline(Span),
}

fn ec_member_receiver_and_prop<'a>(
    m: &Module<'a>,
    callee: Node<'a>,
) -> Option<(Node<'a>, &'a str)> {
    let callee = unwrap_ts_expr(callee);
    if callee.kind() == "member_expression" {
        let obj = unwrap_ts_expr(callee.child_by_field_name("object")?);
        let prop = callee.child_by_field_name("property")?;
        return Some((obj, m.text(prop)));
    }
    None
}

fn ec_is_event_emitter_ctor(m: &Module<'_>, expr: Node<'_>) -> bool {
    let expr = unwrap_ts_expr(expr);
    if expr.kind() != "new_expression" {
        return false;
    }
    let Some(ctor) = expr.child_by_field_name("constructor") else {
        return false;
    };
    let name = compact(m.text(ctor));
    if let Some(resolved) = m.canonical_text(&name, ctor) {
        if resolved.ends_with(".EventEmitter")
            || resolved == "events.EventEmitter"
            || resolved == "node:events.EventEmitter"
            || resolved == "EventEmitter"
        {
            return true;
        }
    }
    name == "EventEmitter" && !m.shadowed("EventEmitter", ctor)
}

fn ec_is_file_open_call(m: &Module<'_>, call: Node<'_>) -> bool {
    let Some(callee) = call.child_by_field_name("function") else {
        return false;
    };
    let raw = compact(m.text(callee));
    if let Some(resolved) = m.canonical_text(&raw, callee) {
        return matches!(
            resolved.as_str(),
            "fs/promises.open"
                | "node:fs/promises.open"
                | "fs.promises.open"
                | "node:fs.promises.open"
                | "fs.openSync"
                | "node:fs.openSync"
        );
    }
    false
}

fn ec_local_binding_span(m: &Module<'_>, func: Node<'_>, name: &str) -> Option<Span> {
    let fspan = Span::of(func);
    m.bindings
        .iter()
        .filter(|(bname, scope, _)| bname == name && fspan.contains(*scope))
        .max_by_key(|(_, _, start)| *start)
        .map(|(_, _, start)| Span {
            start: *start,
            end: *start + name.len(),
        })
}

fn ec_callback_identity(
    m: &Module<'_>,
    func: Node<'_>,
    aliases: &HashMap<String, String>,
    arg: Node<'_>,
) -> Option<CallbackId> {
    let u = unwrap_ts_expr(arg);
    match u.kind() {
        "identifier" => {
            let root_name = resolve_alias(aliases, m.text(u));
            ec_local_binding_span(m, func, &root_name)
                .or_else(|| {
                    m.bindings
                        .iter()
                        .find(|(b, _, _)| b == &root_name)
                        .map(|(_, _, s)| Span {
                            start: *s,
                            end: *s + root_name.len(),
                        })
                })
                .map(CallbackId::Binding)
        }
        "arrow_function" | "function_expression" | "function" => {
            Some(CallbackId::Inline(Span::of(u)))
        }
        _ => None,
    }
}

fn ec_can_throw_or_reject(m: &Module<'_>, node: Node<'_>) -> bool {
    for n in walk(node) {
        match n.kind() {
            "throw_statement" | "await_expression" => return true,
            "call_expression" => {
                if let Some(callee) = n.child_by_field_name("function") {
                    let raw = compact(m.text(callee));
                    if matches!(raw.as_str(), "JSON.parse" | "decodeURIComponent" | "atob")
                        || raw.ends_with(".readFileSync")
                        || raw.ends_with(".writeFileSync")
                        || raw.ends_with(".readSync")
                        || raw.ends_with(".writeSync")
                        || raw.ends_with(".parse")
                    {
                        return true;
                    }
                    if let Some(&target_fn) = m.top.get(&raw) {
                        if own_body_nodes(m, target_fn)
                            .iter()
                            .any(|x| x.kind() == "throw_statement")
                        {
                            return true;
                        }
                    }
                }
            }
            _ => {}
        }
    }
    false
}

fn ec_is_close_of(
    m: &Module<'_>,
    call: Node<'_>,
    aliases: &HashMap<String, String>,
    target: &str,
) -> bool {
    let Some(callee) = call.child_by_field_name("function") else {
        return false;
    };
    if let Some((obj, prop)) = ec_member_receiver_and_prop(m, callee) {
        if prop == "close" && obj.kind() == "identifier" {
            return resolve_alias(aliases, m.text(obj)) == target;
        }
    }
    let raw = compact(m.text(callee));
    if let Some(resolved) = m.canonical_text(&raw, callee) {
        if matches!(resolved.as_str(), "fs.closeSync" | "node:fs.closeSync") {
            if let Some(arg0) = arguments(call).first() {
                let u = unwrap_ts_expr(*arg0);
                return u.kind() == "identifier" && resolve_alias(aliases, m.text(u)) == target;
            }
        }
    }
    false
}

fn ec_is_clear_interval_of(
    m: &Module<'_>,
    call: Node<'_>,
    aliases: &HashMap<String, String>,
    target: &str,
    field: Option<&str>,
) -> bool {
    let Some(callee) = call.child_by_field_name("function") else {
        return false;
    };
    let raw = compact(m.text(callee));
    if raw != "clearInterval" && !raw.ends_with(".clearInterval") {
        return false;
    }
    let args = arguments(call);
    let Some(arg0) = args.first() else {
        return false;
    };
    let u = unwrap_ts_expr(*arg0);
    if let Some(field_name) = field {
        if let Some((obj, prop)) = ec_member_receiver_and_prop(m, u) {
            if m.text(obj) == "this" && prop == field_name {
                return true;
            }
        }
    }
    if u.kind() == "identifier" {
        return resolve_alias(aliases, m.text(u)) == target;
    }
    false
}

fn analyze_ecmascript<F>(m: &Module<'_>, emit: &mut F)
where
    F: FnMut(&'static str, Span, Option<Span>, FindingAssessment, String, Vec<Span>, &[&str]),
{
    // 1. Find module-level EventEmitters
    let mut long_lived_emitters: HashMap<String, Span> = HashMap::new();
    for &n in &m.all {
        if n.kind() == "variable_declarator" && m.enclosing_function(n).is_none() {
            if let (Some(name), Some(val)) = (
                n.child_by_field_name("name"),
                n.child_by_field_name("value"),
            ) {
                if name.kind() == "identifier" && ec_is_event_emitter_ctor(m, val) {
                    long_lived_emitters.insert(m.text(name).to_string(), Span::of(n));
                }
            }
        }
    }
    // Also propagate module-level aliases of emitters
    for &n in &m.all {
        if n.kind() == "variable_declarator" && m.enclosing_function(n).is_none() {
            if let (Some(name), Some(val)) = (
                n.child_by_field_name("name"),
                n.child_by_field_name("value"),
            ) {
                let val = unwrap_ts_expr(val);
                if name.kind() == "identifier" && val.kind() == "identifier" {
                    if let Some(&span) = long_lived_emitters.get(m.text(val)) {
                        long_lived_emitters.insert(m.text(name).to_string(), span);
                    }
                }
            }
        }
    }

    // 2. Analyze classes for setInterval stored in `this.<field>`
    let mut handled_class_intervals: HashSet<Span> = HashSet::new();
    for &cls in &m.all {
        if !matches!(cls.kind(), "class_declaration" | "class") {
            continue;
        }
        let class_nodes = walk(cls);
        let mut cleared_fields: HashSet<String> = HashSet::new();
        for &n in &class_nodes {
            if n.kind() == "call_expression" {
                let Some(callee) = n.child_by_field_name("function") else {
                    continue;
                };
                let raw = compact(m.text(callee));
                if raw == "clearInterval" || raw.ends_with(".clearInterval") {
                    if let Some(arg0) = arguments(n).first() {
                        let u = unwrap_ts_expr(*arg0);
                        if let Some((obj, prop)) = ec_member_receiver_and_prop(m, u) {
                            if m.text(obj) == "this" {
                                cleared_fields.insert(prop.to_string());
                            }
                        } else if u.kind() == "identifier" {
                            // Check if local alias of `this.<field>` inside same method
                            if let Some(enclosing) = m.enclosing_function(n) {
                                let fn_nodes = own_body_nodes(m, enclosing);
                                let alias_name = m.text(u);
                                for &decl in &fn_nodes {
                                    if decl.kind() == "variable_declarator" {
                                        if let (Some(nm), Some(v)) = (
                                            decl.child_by_field_name("name"),
                                            decl.child_by_field_name("value"),
                                        ) {
                                            if m.text(nm) == alias_name {
                                                let v = unwrap_ts_expr(v);
                                                if let Some((obj, prop)) =
                                                    ec_member_receiver_and_prop(m, v)
                                                {
                                                    if m.text(obj) == "this" {
                                                        cleared_fields.insert(prop.to_string());
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        for &n in &class_nodes {
            if n.kind() != "call_expression" {
                continue;
            }
            let Some(callee) = n.child_by_field_name("function") else {
                continue;
            };
            if compact(m.text(callee)) != "setInterval" || m.shadowed("setInterval", callee) {
                continue;
            }
            let func_span = m.enclosing_function(n).map(Span::of);
            if let Some(parent) = n.parent() {
                if parent.kind() == "assignment_expression" {
                    if let Some(lhs) = parent.child_by_field_name("left") {
                        if let Some((obj, prop)) = ec_member_receiver_and_prop(m, lhs) {
                            if m.text(obj) == "this" {
                                handled_class_intervals.insert(Span::of(n));
                                if !cleared_fields.contains(prop) {
                                    emit(
                                        UNCLEARED_TIMER,
                                        Span::of(n),
                                        func_span,
                                        FindingAssessment::Misuse,
                                        format!(
                                            "Interval handle stored on `this.{prop}` is never cleared with `clearInterval(this.{prop})` in teardown."
                                        ),
                                        vec![Span::of(parent)],
                                        CWES_LEAK,
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // 3. Analyze each function for listeners, intervals, and file handles
    for &func in &m.all {
        if !m.lang.functions().contains(&func.kind()) {
            continue;
        }
        let body_nodes = own_body_nodes(m, func);
        if body_nodes.is_empty() {
            continue;
        }
        let func_span = Span::of(func);
        let fname = function_name(m, func);
        let aliases = collect_local_aliases(m, &body_nodes);

        // Identify parameters typed as EventEmitter in TypeScript
        let mut local_long_emitters = long_lived_emitters.clone();
        if m.lang == Lang::TypeScript {
            if let Some(params) = func.child_by_field_name("parameters") {
                for p in walk(params) {
                    if matches!(p.kind(), "required_parameter" | "optional_parameter") {
                        if let (Some(pat), Some(ty)) = (
                            p.child_by_field_name("pattern"),
                            p.child_by_field_name("type"),
                        ) {
                            if pat.kind() == "identifier" && m.text(ty).contains("EventEmitter") {
                                local_long_emitters.insert(m.text(pat).to_string(), Span::of(p));
                            }
                        }
                    }
                }
            }
        }

        // --- A. EventEmitter listener leak (`unremoved-listener`) ---
        let mut removals: Vec<(String, String, CallbackId, Span, bool)> = Vec::new();
        for &n in &body_nodes {
            if n.kind() != "call_expression" {
                continue;
            }
            let Some(callee) = n.child_by_field_name("function") else {
                continue;
            };
            let Some((obj, prop)) = ec_member_receiver_and_prop(m, callee) else {
                continue;
            };
            if !matches!(prop, "off" | "removeListener") || obj.kind() != "identifier" {
                continue;
            }
            let emitter = resolve_alias(&aliases, m.text(obj));
            let args = arguments(n);
            if args.len() < 2 {
                continue;
            }
            let event = literal(args[0], m.source.text).unwrap_or_else(|| compact(m.text(args[0])));
            if let Some(cb_id) = ec_callback_identity(m, func, &aliases, args[1]) {
                let in_finally = nearest_ancestor(n, func, &["finally_clause"]).is_some();
                removals.push((emitter, event, cb_id, Span::of(n), in_finally));
            }
        }

        // Also check if a returned closure removes the listener (intentional unsubscribe pattern)
        let mut returned_removals: Vec<(String, String, CallbackId)> = Vec::new();
        for &n in &body_nodes {
            if n.kind() == "return_statement" {
                for inner in walk(n) {
                    if inner.kind() == "call_expression" {
                        if let Some(callee) = inner.child_by_field_name("function") {
                            if let Some((obj, prop)) = ec_member_receiver_and_prop(m, callee) {
                                if matches!(prop, "off" | "removeListener")
                                    && obj.kind() == "identifier"
                                {
                                    let args = arguments(inner);
                                    if args.len() >= 2 {
                                        let emitter = resolve_alias(&aliases, m.text(obj));
                                        let event = literal(args[0], m.source.text)
                                            .unwrap_or_else(|| compact(m.text(args[0])));
                                        if let Some(cb_id) =
                                            ec_callback_identity(m, func, &aliases, args[1])
                                        {
                                            returned_removals.push((emitter, event, cb_id));
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        for &n in &body_nodes {
            if n.kind() != "call_expression" {
                continue;
            }
            let Some(callee) = n.child_by_field_name("function") else {
                continue;
            };
            let Some((obj, prop)) = ec_member_receiver_and_prop(m, callee) else {
                continue;
            };
            if !matches!(prop, "on" | "addListener") || obj.kind() != "identifier" {
                continue;
            }
            let emitter = resolve_alias(&aliases, m.text(obj));
            let Some(&emitter_span) = local_long_emitters.get(&emitter) else {
                continue;
            };
            let args = arguments(n);
            if args.len() < 2 {
                continue;
            }
            let event = literal(args[0], m.source.text).unwrap_or_else(|| compact(m.text(args[0])));
            let Some(cb_id) = ec_callback_identity(m, func, &aliases, args[1]) else {
                continue;
            };

            if returned_removals
                .iter()
                .any(|(e, ev, id)| e == &emitter && ev == &event && id == &cb_id)
            {
                continue;
            }

            let matched_removal = removals.iter().find(|(e, ev, id, rspan, _)| {
                e == &emitter && ev == &event && id == &cb_id && rspan.start > n.end_byte()
            });

            let leaked = match matched_removal {
                None => true,
                Some((_, _, _, rspan, in_finally)) => {
                    if *in_finally {
                        false
                    } else {
                        // Check if any return or throwing statement occurs between registration and removal
                        body_nodes.iter().any(|s| {
                            s.start_byte() > n.end_byte()
                                && s.end_byte() < rspan.start
                                && (s.kind() == "return_statement" || ec_can_throw_or_reject(m, *s))
                        })
                    }
                }
            };

            if leaked {
                let exit_span = body_nodes
                    .iter()
                    .rev()
                    .find(|s| s.kind() == "return_statement")
                    .map(|s| Span::of(*s))
                    .unwrap_or(func_span);
                emit(
                    UNREMOVED_LISTENER,
                    Span::of(n),
                    Some(func_span),
                    FindingAssessment::Misuse,
                    format!(
                        "`{fname}` registers a `{event}` listener on longer-lived emitter `{emitter}` and can exit with that registration still attached."
                    ),
                    vec![emitter_span, Span::of(n), exit_span],
                    CWES_MEMORY,
                );
            }
        }

        // --- B. Interval handles (`uncleared-timer`) ---
        for &n in &body_nodes {
            if n.kind() != "call_expression" || handled_class_intervals.contains(&Span::of(n)) {
                continue;
            }
            let Some(callee) = n.child_by_field_name("function") else {
                continue;
            };
            if compact(m.text(callee)) != "setInterval" || m.shadowed("setInterval", callee) {
                continue;
            }
            let parent = n.parent();
            // Discarded interval handle (expression_statement)
            if parent.is_some_and(|p| p.kind() == "expression_statement") {
                emit(
                    UNCLEARED_TIMER,
                    Span::of(n),
                    Some(func_span),
                    FindingAssessment::Misuse,
                    format!(
                        "`setInterval` started in `{fname}` discards its timer handle, so it can never be cleared with `clearInterval`."
                    ),
                    vec![Span::of(n)],
                    CWES_LEAK,
                );
                continue;
            }
            // Returned directly
            if parent.is_some_and(|p| p.kind() == "return_statement") {
                continue;
            }
            // Assigned to local variable
            let assigned = parent.and_then(|p| {
                if p.kind() == "variable_declarator" {
                    p.child_by_field_name("name")
                        .filter(|nm| nm.kind() == "identifier")
                        .map(|nm| m.text(nm).to_string())
                } else {
                    None
                }
            });
            if let Some(handle_name) = assigned {
                if is_returned_binding(m, &body_nodes, &aliases, &handle_name) {
                    continue;
                }
                let cleared = body_nodes.iter().any(|c| {
                    c.kind() == "call_expression"
                        && c.start_byte() > n.end_byte()
                        && ec_is_clear_interval_of(m, *c, &aliases, &handle_name, None)
                });
                if !cleared {
                    let assessment = if passed_to_unresolved_call(
                        m,
                        &body_nodes,
                        &aliases,
                        &handle_name,
                        &["clearInterval"],
                    ) {
                        FindingAssessment::Candidate
                    } else {
                        FindingAssessment::Misuse
                    };
                    emit(
                        UNCLEARED_TIMER,
                        Span::of(n),
                        Some(func_span),
                        assessment,
                        format!(
                            "Interval handle `{handle_name}` started in `{fname}` is never cleared with `clearInterval({handle_name})`."
                        ),
                        vec![Span::of(n)],
                        CWES_LEAK,
                    );
                }
            }
        }

        // --- C. File handle not closed on error/rejection paths (`unclosed-handle-on-error`) ---
        for &n in &body_nodes {
            if n.kind() != "call_expression" || !ec_is_file_open_call(m, n) {
                continue;
            }
            // Find assigned variable
            let mut cur = n;
            let mut decl_name: Option<(String, Span)> = None;
            while let Some(p) = cur.parent() {
                if p.kind() == "variable_declarator" {
                    if let Some(nm) = p.child_by_field_name("name") {
                        if nm.kind() == "identifier" {
                            decl_name = Some((m.text(nm).to_string(), Span::of(p)));
                        }
                    }
                    break;
                }
                if !matches!(
                    p.kind(),
                    "await_expression"
                        | "parenthesized_expression"
                        | "as_expression"
                        | "non_null_expression"
                        | "type_assertion"
                ) {
                    break;
                }
                cur = p;
            }
            let Some((handle_name, decl_span)) = decl_name else {
                continue;
            };
            if is_returned_binding(m, &body_nodes, &aliases, &handle_name) {
                continue;
            }

            let closes: Vec<(Span, bool)> = body_nodes
                .iter()
                .filter(|c| {
                    c.kind() == "call_expression"
                        && c.start_byte() > n.end_byte()
                        && ec_is_close_of(m, **c, &aliases, &handle_name)
                })
                .map(|c| {
                    let in_finally = nearest_ancestor(*c, func, &["finally_clause"]).is_some();
                    (Span::of(*c), in_finally)
                })
                .collect();

            if closes.iter().any(|(_, in_finally)| *in_finally) {
                // Verify no throwing statement happens BEFORE the try block containing that finally
                let finally_try_start = body_nodes
                    .iter()
                    .filter(|c| {
                        c.kind() == "call_expression"
                            && c.start_byte() > n.end_byte()
                            && ec_is_close_of(m, **c, &aliases, &handle_name)
                            && nearest_ancestor(**c, func, &["finally_clause"]).is_some()
                    })
                    .filter_map(|c| nearest_ancestor(*c, func, &["try_statement"]))
                    .map(|t| t.start_byte())
                    .min();

                let pre_try_throw = finally_try_start.and_then(|tstart| {
                    body_nodes.iter().find(|s| {
                        s.start_byte() > decl_span.end
                            && s.end_byte() <= tstart
                            && ec_can_throw_or_reject(m, **s)
                    })
                });
                if pre_try_throw.is_none() {
                    continue;
                }
            }

            if closes.is_empty() {
                let assessment = if passed_to_unresolved_call(
                    m,
                    &body_nodes,
                    &aliases,
                    &handle_name,
                    &["close", "closeSync"],
                ) {
                    FindingAssessment::Candidate
                } else {
                    FindingAssessment::Misuse
                };
                emit(
                    UNCLOSED_HANDLE_ON_ERROR,
                    Span::of(n),
                    Some(func_span),
                    assessment,
                    format!(
                        "File handle `{handle_name}` acquired in `{fname}` is never closed before `{fname}` exits."
                    ),
                    vec![decl_span],
                    CWES_LEAK,
                );
                continue;
            }

            // Close exists outside `finally`: look for a throwing/rejecting op or early return between acquisition and close
            let first_close = closes[0].0;
            let throwing_site = body_nodes.iter().find(|s| {
                s.start_byte() > decl_span.end
                    && s.end_byte() < first_close.start
                    && matches!(
                        s.kind(),
                        "expression_statement"
                            | "lexical_declaration"
                            | "variable_declaration"
                            | "return_statement"
                            | "throw_statement"
                    )
                    && (s.kind() == "return_statement" || ec_can_throw_or_reject(m, **s))
            });

            if let Some(throw_node) = throwing_site {
                emit(
                    UNCLOSED_HANDLE_ON_ERROR,
                    Span::of(*throw_node),
                    Some(func_span),
                    FindingAssessment::Misuse,
                    format!(
                        "An error or rejection before closing `{handle_name}` in `{fname}` bypasses cleanup; move `close()` into a `finally` block."
                    ),
                    vec![decl_span, Span::of(*throw_node), first_close],
                    CWES_LEAK,
                );
            }
        }
    }
}

// ============================================================================
// Go
// ============================================================================

#[derive(Clone, Copy, PartialEq, Eq)]
enum GoResourceKind {
    File,
    HttpResponse,
}

fn go_acquisition_kind(m: &Module<'_>, call: Node<'_>, func: Node<'_>) -> Option<GoResourceKind> {
    let callee = call.child_by_field_name("function")?;
    let raw = compact(m.text(callee));
    if let Some(resolved) = m.canonical_text(&raw, callee) {
        if matches!(resolved.as_str(), "os.Open" | "os.Create" | "os.OpenFile") {
            return Some(GoResourceKind::File);
        }
        if matches!(
            resolved.as_str(),
            "net/http.Get" | "net/http.Post" | "net/http.PostForm" | "net/http.Head"
        ) {
            return Some(GoResourceKind::HttpResponse);
        }
    }
    if let Some((recv, method)) = raw.rsplit_once('.') {
        if matches!(method, "Get" | "Do" | "Post" | "PostForm" | "Head") {
            // Check if receiver is typed *http.Client / http.Client or created by .Client() / http.DefaultClient
            if recv == "http.DefaultClient" {
                return Some(GoResourceKind::HttpResponse);
            }
            if let Some(params) = func.child_by_field_name("parameters") {
                for p in walk(params) {
                    if p.kind() == "parameter_declaration" {
                        let ty = p
                            .child_by_field_name("type")
                            .map(|t| compact(m.text(t)))
                            .unwrap_or_default();
                        if ty.contains("http.Client") {
                            for nm in p.children_by_field_name("name", &mut p.walk()) {
                                if m.text(nm) == recv {
                                    return Some(GoResourceKind::HttpResponse);
                                }
                            }
                        }
                    }
                }
            }
            for n in own_body_nodes(m, func) {
                if matches!(n.kind(), "short_var_declaration" | "assignment_statement") {
                    if let (Some(l), Some(r)) = (
                        n.child_by_field_name("left"),
                        n.child_by_field_name("right"),
                    ) {
                        if compact(m.text(l)) == recv
                            && (m.text(r).contains("http.Client")
                                || m.text(r).contains(".Client()"))
                        {
                            return Some(GoResourceKind::HttpResponse);
                        }
                    }
                }
            }
        }
    }
    None
}

fn go_is_close_of(
    m: &Module<'_>,
    call: Node<'_>,
    aliases: &HashMap<String, String>,
    handle: &str,
    kind: GoResourceKind,
) -> bool {
    let Some(callee) = call.child_by_field_name("function") else {
        return false;
    };
    let raw = compact(m.text(callee));
    match kind {
        GoResourceKind::File => {
            if let Some((recv, "Close")) = raw.rsplit_once('.') {
                return resolve_alias(aliases, recv) == handle;
            }
            false
        }
        GoResourceKind::HttpResponse => {
            if let Some(prefix) = raw.strip_suffix(".Body.Close") {
                return resolve_alias(aliases, prefix) == handle;
            }
            false
        }
    }
}

fn go_err_guard_span(acq_stmt: Node<'_>, m: &Module<'_>, err_var: Option<&str>) -> Option<Span> {
    let next = acq_stmt.next_named_sibling()?;
    if next.kind() != "if_statement" {
        return None;
    }
    let cond = next.child_by_field_name("condition")?;
    let cond_text = compact(m.text(cond));
    let err_name = err_var.unwrap_or("err");
    if cond_text == format!("{err_name}!=nil") || cond_text == format!("nil!={err_name}") {
        return Some(Span::of(next));
    }
    None
}

fn analyze_go<F>(m: &Module<'_>, emit: &mut F)
where
    F: FnMut(&'static str, Span, Option<Span>, FindingAssessment, String, Vec<Span>, &[&str]),
{
    for &func in &m.all {
        if !m.lang.functions().contains(&func.kind()) {
            continue;
        }
        let body_nodes = own_body_nodes(m, func);
        if body_nodes.is_empty() {
            continue;
        }
        let func_span = Span::of(func);
        let fname = function_name(m, func);
        let aliases = collect_local_aliases(m, &body_nodes);

        for &n in &body_nodes {
            if n.kind() != "call_expression" {
                continue;
            }
            let Some(kind) = go_acquisition_kind(m, n, func) else {
                continue;
            };
            // Find LHS variable(s)
            let Some(stmt) = nearest_ancestor(
                n,
                func,
                &["short_var_declaration", "assignment_statement", "var_spec"],
            ) else {
                continue;
            };
            let Some(lhs) = stmt
                .child_by_field_name("left")
                .or_else(|| stmt.child_by_field_name("name"))
            else {
                continue;
            };
            let lhs_ids: Vec<&str> = if lhs.kind() == "expression_list" {
                lhs.named_children(&mut lhs.walk())
                    .filter(|c| c.kind() == "identifier")
                    .map(|c| m.text(c))
                    .collect()
            } else if lhs.kind() == "identifier" {
                vec![m.text(lhs)]
            } else {
                vec![]
            };
            let Some(&handle_name) = lhs_ids.first() else {
                continue;
            };
            if handle_name == "_" {
                continue;
            }
            let err_name = lhs_ids.get(1).copied();

            // Returned from factory -> ownership transferred
            if is_returned_binding(m, &body_nodes, &aliases, handle_name) {
                continue;
            }

            let err_guard = go_err_guard_span(stmt, m, err_name);
            let live_after = err_guard.map(|g| g.end).unwrap_or(stmt.end_byte());

            // Check enclosing loop within this same function
            let enclosing_loop = nearest_ancestor(stmt, func, &["for_statement"]);

            // Find all `defer` statements closing this handle in this function
            let defers: Vec<Node<'_>> = body_nodes
                .iter()
                .copied()
                .filter(|d| {
                    d.kind() == "defer_statement"
                        && d.start_byte() > stmt.end_byte()
                        && walk(*d).iter().any(|c| {
                            c.kind() == "call_expression"
                                && go_is_close_of(m, *c, &aliases, handle_name, kind)
                        })
                })
                .collect();

            // --- Mechanism: `deferred-close-in-loop` ---
            if let Some(loop_node) = enclosing_loop {
                let loop_span = Span::of(loop_node);
                if let Some(defer_in_loop) =
                    defers.iter().find(|d| loop_span.contains(Span::of(**d)))
                {
                    let noun = match kind {
                        GoResourceKind::File => "file",
                        GoResourceKind::HttpResponse => "HTTP response body",
                    };
                    let plural = match kind {
                        GoResourceKind::File => "descriptors",
                        GoResourceKind::HttpResponse => "connections",
                    };
                    emit(
                        DEFERRED_CLOSE_IN_LOOP,
                        Span::of(*defer_in_loop),
                        Some(func_span),
                        FindingAssessment::Misuse,
                        format!(
                            "Each successful iteration opens a {noun}. Its close is deferred until `{fname}` returns, so {plural} can accumulate across iterations."
                        ),
                        vec![Span::of(n), Span::of(*defer_in_loop), loop_span],
                        CWES_LEAK,
                    );
                    continue;
                }
            }

            // --- Mechanism: `unclosed-handle-on-error` ---
            // Find direct (non-deferred) Close() calls on this handle, noting whether
            // they execute unconditionally in the acquisition's block (including `if err := f.Close(); ...`).
            let stmt_block = stmt.parent();
            let direct_closes: Vec<(Span, bool)> = body_nodes
                .iter()
                .copied()
                .filter(|c| {
                    c.kind() == "call_expression"
                        && c.start_byte() > stmt.end_byte()
                        && nearest_ancestor(*c, func, &["defer_statement"]).is_none()
                        && go_is_close_of(m, *c, &aliases, handle_name, kind)
                })
                .map(|c| {
                    let uncond = stmt_block.is_some_and(|blk| {
                        let mut cur = c;
                        while let Some(p) = cur.parent() {
                            if p == blk {
                                return true;
                            }
                            if p.kind() == "block" {
                                return false;
                            }
                            cur = p;
                        }
                        false
                    });
                    (Span::of(c), uncond)
                })
                .collect();

            // Check if a function-scoped defer covers all returns after `live_after`
            let first_defer = defers.first().map(|d| Span::of(*d));
            let defer_covers_all = first_defer.is_some_and(|dspan| {
                !body_nodes.iter().any(|r| {
                    r.kind() == "return_statement"
                        && r.start_byte() >= live_after
                        && r.end_byte() < dspan.start
                })
            });
            if defer_covers_all {
                continue;
            }

            // Look for any `return_statement` after `live_after` where neither a defer nor a direct close has run on that path
            let early_return = body_nodes.iter().find(|r| {
                if r.kind() != "return_statement" || r.start_byte() < live_after {
                    return false;
                }
                // Ignore if a defer was already registered before this return
                if first_defer.is_some_and(|d| d.end <= r.start_byte()) {
                    return false;
                }
                // Check if an unconditional direct close or same-block close ran before this return
                let r_parent = r.parent();
                let closed_before = direct_closes.iter().any(|(c, uncond)| {
                    c.end <= r.start_byte()
                        && (*uncond || r_parent.is_some_and(|p| Span::of(p).contains(*c)))
                });
                !closed_before
            });

            if let Some(ret_node) = early_return {
                let what = match kind {
                    GoResourceKind::File => format!("file handle `{handle_name}`"),
                    GoResourceKind::HttpResponse => {
                        format!("HTTP response body `{handle_name}.Body`")
                    }
                };
                let assessment = if direct_closes.is_empty()
                    && passed_to_unresolved_call(
                        m,
                        &body_nodes,
                        &aliases,
                        handle_name,
                        &["Close", "io.ReadFull", "io.Copy", "io.ReadAll"],
                    ) {
                    FindingAssessment::Candidate
                } else {
                    FindingAssessment::Misuse
                };
                emit(
                    UNCLOSED_HANDLE_ON_ERROR,
                    Span::of(*ret_node),
                    Some(func_span),
                    assessment,
                    format!(
                        "`{fname}` can return without closing {what}; add `defer` or close it on every exit path."
                    ),
                    vec![Span::of(n), Span::of(*ret_node)],
                    CWES_LEAK,
                );
            } else if direct_closes.is_empty() && first_defer.is_none() {
                let what = match kind {
                    GoResourceKind::File => format!("file handle `{handle_name}`"),
                    GoResourceKind::HttpResponse => {
                        format!("HTTP response body `{handle_name}.Body`")
                    }
                };
                emit(
                    UNCLOSED_HANDLE_ON_ERROR,
                    Span::of(n),
                    Some(func_span),
                    FindingAssessment::Misuse,
                    format!("`{fname}` acquires {what} and exits without closing it."),
                    vec![Span::of(n)],
                    CWES_LEAK,
                );
            }
        }
    }
}

// ============================================================================
// Python
// ============================================================================

struct PyClassInfo {
    has_close: bool,
    raising_methods: HashMap<String, Span>,
}

fn py_collect_classes(m: &Module<'_>) -> HashMap<String, PyClassInfo> {
    let mut classes = HashMap::new();
    for &n in &m.all {
        if n.kind() != "class_definition" {
            continue;
        }
        let Some(name_node) = n.child_by_field_name("name") else {
            continue;
        };
        let cname = m.text(name_node).to_string();
        let mut info = PyClassInfo {
            has_close: false,
            raising_methods: HashMap::new(),
        };
        if let Some(body) = n.child_by_field_name("body") {
            for child in body.named_children(&mut body.walk()) {
                let method = if child.kind() == "decorated_definition" {
                    child.child_by_field_name("definition")
                } else {
                    Some(child)
                };
                let Some(method) = method.filter(|x| x.kind() == "function_definition") else {
                    continue;
                };
                let Some(mname) = method.child_by_field_name("name").map(|x| m.text(x)) else {
                    continue;
                };
                if mname == "close" {
                    info.has_close = true;
                }
                if let Some(raise_node) = own_body_nodes(m, method)
                    .into_iter()
                    .find(|x| x.kind() == "raise_statement")
                {
                    info.raising_methods
                        .insert(mname.to_string(), Span::of(raise_node));
                }
            }
        }
        classes.insert(cname, info);
    }
    classes
}

fn py_is_close_of(
    m: &Module<'_>,
    call: Node<'_>,
    aliases: &HashMap<String, String>,
    handle: &str,
) -> bool {
    let Some(callee) = call.child_by_field_name("function") else {
        return false;
    };
    let raw = compact(m.text(callee));
    if let Some((recv, "close")) = raw.rsplit_once('.') {
        return resolve_alias(aliases, recv) == handle;
    }
    false
}

fn analyze_python<F>(project: &Project<'_>, doc_idx: usize, m: &Module<'_>, emit: &mut F)
where
    F: FnMut(&'static str, Span, Option<Span>, FindingAssessment, String, Vec<Span>, &[&str]),
{
    let classes = py_collect_classes(m);

    // 1. Collect module-level mutable collections (e.g., `listeners = []`)
    let mut module_collections: HashMap<String, Span> = HashMap::new();
    for &n in &m.all {
        if n.kind() == "assignment" && m.enclosing_function(n).is_none() {
            if let (Some(l), Some(r)) = (
                n.child_by_field_name("left"),
                n.child_by_field_name("right"),
            ) {
                if l.kind() == "identifier" && matches!(r.kind(), "list" | "set" | "dictionary") {
                    module_collections.insert(m.text(l).to_string(), Span::of(n));
                }
            }
        }
    }

    // 2. Index helpers that append/add a parameter into a module-level collection
    // helper_name -> (param_index, collection_name, append_span)
    let mut registry_helpers: HashMap<String, (usize, String, Span)> = HashMap::new();
    for (fname, &fnode) in &m.top {
        if fnode.kind() != "function_definition" {
            continue;
        }
        let params: Vec<&str> = parameters(fnode).into_iter().map(|p| m.text(p)).collect();
        for n in own_body_nodes(m, fnode) {
            if n.kind() != "call" {
                continue;
            }
            let Some(callee) = n.child_by_field_name("function") else {
                continue;
            };
            let raw = compact(m.text(callee));
            if let Some((coll, method)) = raw.rsplit_once('.') {
                if matches!(method, "append" | "add") && module_collections.contains_key(coll) {
                    if let Some(arg0) = arguments(n).first() {
                        if arg0.kind() == "identifier" {
                            if let Some(pidx) = params.iter().position(|p| *p == m.text(*arg0)) {
                                registry_helpers
                                    .insert(fname.clone(), (pidx, coll.to_string(), Span::of(n)));
                            }
                        }
                    }
                }
            }
        }
    }

    // 3. Analyze each function
    for &func in &m.all {
        if func.kind() != "function_definition" {
            continue;
        }
        let body_nodes = own_body_nodes(m, func);
        if body_nodes.is_empty() {
            continue;
        }
        let func_span = Span::of(func);
        let fname = function_name(m, func);
        let aliases = collect_local_aliases(m, &body_nodes);

        // --- A. Closeable handles (`unclosed-handle-on-error`) ---
        for &n in &body_nodes {
            if n.kind() != "call" {
                continue;
            }
            let Some(callee) = n.child_by_field_name("function") else {
                continue;
            };
            let raw = compact(m.text(callee));
            let acq_class: Option<Option<&str>> = if raw == "open" && !m.shadowed("open", callee) {
                Some(None)
            } else if classes.get(&raw).is_some_and(|c| c.has_close) {
                Some(Some(raw.as_str()))
            } else {
                None
            };
            let Some(class_name) = acq_class else {
                continue;
            };

            // Context manager `with ...:` safely closes on all exits
            if nearest_ancestor(n, func, &["with_item", "with_statement"]).is_some() {
                continue;
            }

            // Must be assigned to a local binding
            let Some(assign) = n.parent().filter(|p| p.kind() == "assignment") else {
                continue;
            };
            let Some(lhs) = assign
                .child_by_field_name("left")
                .filter(|l| l.kind() == "identifier")
            else {
                continue;
            };
            let handle_name = m.text(lhs);
            if is_returned_binding(m, &body_nodes, &aliases, handle_name) {
                continue;
            }

            let closes: Vec<(Span, bool)> = body_nodes
                .iter()
                .filter(|c| {
                    c.kind() == "call"
                        && c.start_byte() > n.end_byte()
                        && py_is_close_of(m, **c, &aliases, handle_name)
                })
                .map(|c| {
                    let in_finally = nearest_ancestor(*c, func, &["finally_clause"]).is_some();
                    (Span::of(*c), in_finally)
                })
                .collect();

            if closes.iter().any(|(_, in_finally)| *in_finally) {
                continue;
            }

            if closes.is_empty() {
                let assessment =
                    if passed_to_unresolved_call(m, &body_nodes, &aliases, handle_name, &["close"])
                    {
                        FindingAssessment::Candidate
                    } else {
                        FindingAssessment::Misuse
                    };
                emit(
                    UNCLOSED_HANDLE_ON_ERROR,
                    Span::of(n),
                    Some(func_span),
                    assessment,
                    format!(
                        "Handle `{handle_name}` acquired in `{fname}` is never closed before `{fname}` exits."
                    ),
                    vec![Span::of(assign)],
                    CWES_LEAK,
                );
                continue;
            }

            let first_close = closes[0].0;
            // Find any operation between acquisition and close that can raise
            let mut raising_evidence: Option<(Span, Option<Span>)> = None;
            for &op in &body_nodes {
                if op.start_byte() <= assign.end_byte() || op.end_byte() >= first_close.start {
                    continue;
                }
                if op.kind() == "raise_statement" {
                    raising_evidence = Some((Span::of(op), None));
                    break;
                }
                if op.kind() == "call" {
                    if let Some(op_callee) = op.child_by_field_name("function") {
                        let op_raw = compact(m.text(op_callee));
                        if let Some((recv, method)) = op_raw.rsplit_once('.') {
                            if resolve_alias(&aliases, recv) == handle_name {
                                if let Some(cname) = class_name {
                                    if let Some(rspan) = classes
                                        .get(cname)
                                        .and_then(|ci| ci.raising_methods.get(method))
                                    {
                                        raising_evidence = Some((Span::of(op), Some(*rspan)));
                                        break;
                                    }
                                }
                                if matches!(method, "read" | "write" | "readline" | "readlines") {
                                    raising_evidence = Some((Span::of(op), None));
                                    break;
                                }
                            }
                        }
                        if matches!(
                            op_raw.as_str(),
                            "json.loads" | "json.load" | "int" | "float"
                        ) {
                            raising_evidence = Some((Span::of(op), None));
                            break;
                        }
                        // Check resolved function in project for `raise`
                        let call_obj = crate::project::Call {
                            range: Span::of(op),
                            callee: op_raw.clone(),
                            at: op_callee,
                            args: arguments(op),
                        };
                        if let Some((target_doc, target_fn)) =
                            project.resolve_call(doc_idx, &call_obj)
                        {
                            if let Some(tm) = project.module(target_doc) {
                                if let Some(rnode) = own_body_nodes(tm, target_fn)
                                    .into_iter()
                                    .find(|x| x.kind() == "raise_statement")
                                {
                                    raising_evidence = Some((
                                        Span::of(op),
                                        (target_doc == doc_idx).then(|| Span::of(rnode)),
                                    ));
                                    break;
                                }
                            }
                        }
                    }
                }
            }

            if let Some((op_span, resolved_raise)) = raising_evidence {
                let mut ev = vec![Span::of(assign), op_span, first_close];
                if let Some(rs) = resolved_raise {
                    ev.push(rs);
                }
                emit(
                    UNCLOSED_HANDLE_ON_ERROR,
                    op_span,
                    Some(func_span),
                    FindingAssessment::Misuse,
                    format!(
                        "An exception raised before `{handle_name}.close()` in `{fname}` skips cleanup; use a `with` statement or `try/finally`."
                    ),
                    ev,
                    CWES_LEAK,
                );
            }
        }

        // --- B. Callback retained by module-level registry (`unremoved-listener`) ---
        // Skip helpers that are themselves the thin registry wrapper (`subscribe(fn)`).
        if registry_helpers.contains_key(&fname) {
            continue;
        }
        let local_defs: HashSet<String> = body_nodes
            .iter()
            .filter(|n| n.kind() == "function_definition")
            .filter_map(|n| {
                n.child_by_field_name("name")
                    .map(|nm| m.text(nm).to_string())
            })
            .collect();

        for &n in &body_nodes {
            if n.kind() != "call" {
                continue;
            }
            let Some(callee) = n.child_by_field_name("function") else {
                continue;
            };
            let raw = compact(m.text(callee));
            let args = arguments(n);

            // Check either resolved helper `subscribe(cb)` or direct `listeners.append(cb)`
            let target_info: Option<(String, Span, Option<Span>, Node<'_>)> =
                if let Some((pidx, coll, append_span)) = registry_helpers.get(&raw) {
                    args.get(*pidx).map(|&cb| {
                        (
                            coll.clone(),
                            module_collections[coll],
                            Some(*append_span),
                            cb,
                        )
                    })
                } else if let Some((coll, method)) = raw.rsplit_once('.') {
                    if matches!(method, "append" | "add") {
                        module_collections.get(coll).and_then(|&cspan| {
                            args.first().map(|&cb| (coll.to_string(), cspan, None, cb))
                        })
                    } else {
                        None
                    }
                } else {
                    None
                };

            let Some((coll_name, coll_span, helper_append, cb_node)) = target_info else {
                continue;
            };
            let is_fresh_callback = cb_node.kind() == "lambda"
                || (cb_node.kind() == "identifier"
                    && local_defs.contains(&resolve_alias(&aliases, m.text(cb_node))));
            if !is_fresh_callback {
                continue;
            }

            // Check if removed from the same module collection before `func` exits
            let removed = body_nodes.iter().any(|c| {
                c.kind() == "call"
                    && c.start_byte() > n.end_byte()
                    && c.child_by_field_name("function").is_some_and(|f| {
                        let r = compact(m.text(f));
                        r == format!("{coll_name}.remove")
                            || r == format!("{coll_name}.pop")
                            || r == format!("{coll_name}.discard")
                            || r == format!("{coll_name}.clear")
                    })
            });

            if !removed {
                let mut ev = vec![coll_span, Span::of(n)];
                if let Some(aspan) = helper_append {
                    ev.push(aspan);
                }
                emit(
                    UNREMOVED_LISTENER,
                    Span::of(n),
                    Some(func_span),
                    FindingAssessment::Misuse,
                    format!(
                        "`{fname}` registers a fresh callback into module-level `{coll_name}` and returns with the callback still retained."
                    ),
                    ev,
                    CWES_MEMORY,
                );
            }
        }
    }
}

// ============================================================================
// Rust
// ============================================================================

fn rust_base_type(raw: &str) -> String {
    let trimmed = raw
        .trim()
        .trim_start_matches('&')
        .trim_start_matches("mut ")
        .trim();
    let without_generics = trimmed.split('<').next().unwrap_or(trimmed).trim();
    without_generics
        .rsplit("::")
        .next()
        .unwrap_or(without_generics)
        .to_string()
}

fn rust_extract_inner_type(raw: &str) -> Vec<String> {
    let mut out = vec![rust_base_type(raw)];
    if let Some(start) = raw.find('<') {
        if let Some(end) = raw.rfind('>') {
            let inner = &raw[start + 1..end];
            for part in inner.split(',') {
                out.push(rust_base_type(part));
            }
        }
    }
    out
}

fn rust_drop_releases_resource(m: &Module<'_>, impl_node: Node<'_>) -> bool {
    let Some(body) = impl_node.child_by_field_name("body") else {
        return false;
    };
    for n in walk(body) {
        match n.kind() {
            "assignment_expression" | "compound_assignment_expr" | "unsafe_block" => return true,
            "call_expression" => {
                if let Some(callee) = n.child_by_field_name("function") {
                    let raw = compact(m.text(callee));
                    if raw.ends_with(".set")
                        || raw.ends_with(".fetch_add")
                        || raw.ends_with(".fetch_sub")
                        || raw.ends_with(".store")
                        || raw.ends_with(".close")
                        || raw.ends_with(".release")
                        || raw.ends_with(".unlock")
                        || raw.ends_with(".push")
                        || raw.ends_with(".decrement")
                        || raw.ends_with(".free")
                    {
                        return true;
                    }
                }
            }
            _ => {}
        }
    }
    false
}

fn rust_is_mem_forget(m: &Module<'_>, callee: Node<'_>) -> bool {
    let raw = compact(m.text(callee));
    if matches!(
        raw.as_str(),
        "std::mem::forget" | "core::mem::forget" | "mem::forget"
    ) {
        return true;
    }
    if let Some(resolved) = m.canonical_text(&raw, callee) {
        return matches!(resolved.as_str(), "std::mem::forget" | "core::mem::forget");
    }
    false
}

fn rust_is_rc_or_arc_new(m: &Module<'_>, callee: Node<'_>) -> bool {
    let raw = compact(m.text(callee));
    if matches!(
        raw.as_str(),
        "Rc::new" | "std::rc::Rc::new" | "Arc::new" | "std::sync::Arc::new"
    ) {
        return true;
    }
    if let Some(resolved) = m.canonical_text(&raw, callee) {
        return matches!(
            resolved.as_str(),
            "std::rc::Rc::new" | "std::sync::Arc::new"
        );
    }
    false
}

fn rust_strong_clone_target(
    m: &Module<'_>,
    expr: Node<'_>,
    rc_bindings: &HashMap<String, Span>,
) -> Option<String> {
    for n in walk(expr) {
        if n.kind() != "call_expression" {
            continue;
        }
        let Some(callee) = n.child_by_field_name("function") else {
            continue;
        };
        let raw = compact(m.text(callee));
        // Explicitly ignore Weak downgrade
        if raw.ends_with("::downgrade") || raw == "downgrade" {
            continue;
        }
        if matches!(
            raw.as_str(),
            "Rc::clone" | "std::rc::Rc::clone" | "Arc::clone" | "std::sync::Arc::clone"
        ) {
            if let Some(arg0) = arguments(n).first() {
                let text = compact(m.text(*arg0)).trim_start_matches('&').to_string();
                if rc_bindings.contains_key(&text) {
                    return Some(text);
                }
            }
        } else if let Some((recv, "clone")) = raw.rsplit_once('.') {
            if rc_bindings.contains_key(recv) {
                return Some(recv.to_string());
            }
        }
    }
    None
}

fn analyze_rust<F>(m: &Module<'_>, emit: &mut F)
where
    F: FnMut(&'static str, Span, Option<Span>, FindingAssessment, String, Vec<Span>, &[&str]),
{
    // 1. Index `impl Drop for Type` blocks that perform resource release
    let mut drop_types: HashMap<String, Span> = HashMap::new();
    for &n in &m.all {
        if n.kind() != "impl_item" {
            continue;
        }
        let Some(trait_node) = n.child_by_field_name("trait") else {
            continue;
        };
        let trait_name = rust_base_type(m.text(trait_node));
        if trait_name != "Drop" {
            continue;
        }
        if let Some(ty_node) = n.child_by_field_name("type") {
            if rust_drop_releases_resource(m, n) {
                drop_types.insert(rust_base_type(m.text(ty_node)), Span::of(n));
            }
        }
    }

    // 2. Index constructors/methods returning a Drop type (or Option/Result of it)
    let mut producers: HashMap<String, String> = HashMap::new();
    for &f in &m.all {
        if f.kind() != "function_item" {
            continue;
        }
        let Some(name_node) = f.child_by_field_name("name") else {
            continue;
        };
        let Some(ret_node) = f.child_by_field_name("return_type") else {
            continue;
        };
        for ty in rust_extract_inner_type(m.text(ret_node)) {
            if drop_types.contains_key(&ty) {
                producers.insert(m.text(name_node).to_string(), ty);
                break;
            }
        }
    }

    // 3. Analyze each function
    for &func in &m.all {
        if !m.lang.functions().contains(&func.kind()) {
            continue;
        }
        let body_nodes = own_body_nodes(m, func);
        if body_nodes.is_empty() {
            continue;
        }
        let func_span = Span::of(func);
        let fname = function_name(m, func);
        let aliases = collect_local_aliases(m, &body_nodes);

        // --- A. `forgotten-drop-guard` ---
        // Track bindings whose type has a resource-releasing Drop impl: var -> (TypeName, acq_span)
        let mut drop_bindings: HashMap<String, (String, Span)> = HashMap::new();

        for &n in &body_nodes {
            // `let g = Guard { ... }` or `let g = pool.checkout()...`
            if n.kind() == "let_declaration" {
                if let (Some(pat), Some(val)) = (
                    n.child_by_field_name("pattern"),
                    n.child_by_field_name("value"),
                ) {
                    if pat.kind() == "identifier" {
                        let var = m.text(pat).to_string();
                        let val_u = unwrap_value(val);
                        if val_u.kind() == "struct_expression" {
                            if let Some(ty) = val_u.child_by_field_name("name") {
                                let base = rust_base_type(m.text(ty));
                                if drop_types.contains_key(&base) {
                                    drop_bindings.insert(var, (base, Span::of(n)));
                                }
                            }
                        } else if val_u.kind() == "call_expression" {
                            if let Some(callee) = val_u.child_by_field_name("function") {
                                let raw = compact(m.text(callee));
                                let method = raw
                                    .rsplit_once('.')
                                    .or_else(|| raw.rsplit_once("::"))
                                    .map(|(_, s)| s)
                                    .unwrap_or(&raw);
                                if let Some(ty) = producers.get(method) {
                                    drop_bindings.insert(var, (ty.clone(), Span::of(n)));
                                }
                            }
                        }
                    }
                }
            }
            // `match pool.checkout() { Some(conn) => ... }` or `if let Some(conn) = pool.checkout()`
            if n.kind() == "match_expression" {
                if let (Some(val), Some(body)) = (
                    n.child_by_field_name("value"),
                    n.child_by_field_name("body"),
                ) {
                    let produced_ty = walk(val).into_iter().find_map(|c| {
                        if c.kind() == "call_expression" {
                            let callee = c.child_by_field_name("function")?;
                            let raw = compact(m.text(callee));
                            let method = raw
                                .rsplit_once('.')
                                .or_else(|| raw.rsplit_once("::"))
                                .map(|(_, s)| s)
                                .unwrap_or(&raw);
                            producers.get(method).cloned()
                        } else {
                            None
                        }
                    });
                    if let Some(ty) = produced_ty {
                        for arm in body.named_children(&mut body.walk()) {
                            if arm.kind() == "match_arm" {
                                if let Some(pat) = arm.child_by_field_name("pattern") {
                                    for p in walk(pat) {
                                        if p.kind() == "tuple_struct_pattern" {
                                            let ptext = compact(m.text(p));
                                            if ptext.starts_with("Some(")
                                                || ptext.starts_with("Ok(")
                                            {
                                                for id in walk(p) {
                                                    if id.kind() == "identifier"
                                                        && !matches!(m.text(id), "Some" | "Ok")
                                                    {
                                                        drop_bindings.insert(
                                                            m.text(id).to_string(),
                                                            (ty.clone(), Span::of(val)),
                                                        );
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if n.kind() == "let_condition" {
                if let (Some(pat), Some(val)) = (
                    n.child_by_field_name("pattern"),
                    n.child_by_field_name("value"),
                ) {
                    let produced_ty = walk(val).into_iter().find_map(|c| {
                        if c.kind() == "call_expression" {
                            let callee = c.child_by_field_name("function")?;
                            let raw = compact(m.text(callee));
                            let method = raw
                                .rsplit_once('.')
                                .or_else(|| raw.rsplit_once("::"))
                                .map(|(_, s)| s)
                                .unwrap_or(&raw);
                            producers.get(method).cloned()
                        } else {
                            None
                        }
                    });
                    if let Some(ty) = produced_ty {
                        for id in walk(pat) {
                            if id.kind() == "identifier" && !matches!(m.text(id), "Some" | "Ok") {
                                drop_bindings
                                    .insert(m.text(id).to_string(), (ty.clone(), Span::of(val)));
                            }
                        }
                    }
                }
            }
        }

        // Check `mem::forget(arg)` calls
        for &n in &body_nodes {
            if n.kind() != "call_expression" {
                continue;
            }
            let Some(callee) = n.child_by_field_name("function") else {
                continue;
            };
            if !rust_is_mem_forget(m, callee) {
                continue;
            }
            let args = arguments(n);
            let Some(arg0) = args.first() else {
                continue;
            };
            let arg_u = unwrap_value(*arg0);
            if arg_u.kind() == "identifier" {
                let root_name = resolve_alias(&aliases, m.text(arg_u));
                if let Some((ty, acq_span)) = drop_bindings.get(&root_name) {
                    let drop_span = drop_types[ty];
                    emit(
                        FORGOTTEN_DROP_GUARD,
                        Span::of(n),
                        Some(func_span),
                        FindingAssessment::Misuse,
                        format!(
                            "`std::mem::forget({root_name})` in `{fname}` skips `impl Drop for {ty}`, preventing its destructor from releasing the resource."
                        ),
                        vec![*acq_span, Span::of(n), drop_span],
                        CWES_LEAK,
                    );
                }
            }
        }

        // --- B. `rc-reference-cycle` ---
        let mut rc_bindings: HashMap<String, Span> = HashMap::new();
        for &n in &body_nodes {
            if n.kind() == "let_declaration" {
                if let (Some(pat), Some(val)) = (
                    n.child_by_field_name("pattern"),
                    n.child_by_field_name("value"),
                ) {
                    if pat.kind() == "identifier" {
                        let val_u = unwrap_value(val);
                        if val_u.kind() == "call_expression" {
                            if let Some(callee) = val_u.child_by_field_name("function") {
                                if rust_is_rc_or_arc_new(m, callee) {
                                    rc_bindings.insert(m.text(pat).to_string(), Span::of(n));
                                }
                            }
                        }
                    }
                }
            }
        }

        if rc_bindings.len() >= 2 {
            // Build directed strong-edge graph: src -> Vec<(dst, edge_span)>
            let mut edges: BTreeMap<String, Vec<(String, Span)>> = BTreeMap::new();
            for &n in &body_nodes {
                if n.kind() == "assignment_expression" {
                    let (Some(lhs), Some(rhs)) = (
                        n.child_by_field_name("left"),
                        n.child_by_field_name("right"),
                    ) else {
                        continue;
                    };
                    // Find which local Rc is being mutated on LHS via `borrow_mut()`
                    let lhs_text = compact(m.text(lhs));
                    if !lhs_text.contains("borrow_mut()") {
                        continue;
                    }
                    let src = lhs_text
                        .trim_start_matches('*')
                        .split('.')
                        .next()
                        .unwrap_or("")
                        .to_string();
                    if !rc_bindings.contains_key(&src) {
                        continue;
                    }
                    if compact(m.text(rhs)) == "None" {
                        // Breaking the reference edge
                        edges.remove(&src);
                    } else if let Some(dst) = rust_strong_clone_target(m, rhs, &rc_bindings) {
                        edges.entry(src).or_default().push((dst, Span::of(n)));
                    }
                } else if n.kind() == "call_expression" {
                    // Handle `a.children.borrow_mut().push(Rc::clone(&b))` or `.replace(Rc::clone(&b))`
                    if let Some(callee) = n.child_by_field_name("function") {
                        let ctext = compact(m.text(callee));
                        if ctext.contains("borrow_mut()")
                            && (ctext.ends_with(".push") || ctext.ends_with(".replace"))
                        {
                            let src = ctext.split('.').next().unwrap_or("").to_string();
                            if rc_bindings.contains_key(&src) {
                                if let Some(arg0) = arguments(n).first() {
                                    if let Some(dst) =
                                        rust_strong_clone_target(m, *arg0, &rc_bindings)
                                    {
                                        edges.entry(src).or_default().push((dst, Span::of(n)));
                                    }
                                }
                            }
                        }
                    }
                }
            }

            // Detect directed cycles among non-escaping local Rc allocations
            let mut reported_cycles: BTreeSet<Vec<String>> = BTreeSet::new();
            for start in edges.keys() {
                let mut stack: Vec<(String, Vec<String>, Vec<Span>)> =
                    vec![(start.clone(), vec![start.clone()], vec![])];
                while let Some((curr, path, edge_spans)) = stack.pop() {
                    if let Some(neighbors) = edges.get(&curr) {
                        for (next, wspan) in neighbors {
                            if next == start && path.len() >= 2 {
                                // Check that local owners do not escape via return
                                if path
                                    .iter()
                                    .any(|v| is_returned_binding(m, &body_nodes, &aliases, v))
                                {
                                    continue;
                                }
                                let mut canonical = path.clone();
                                canonical.sort();
                                if reported_cycles.insert(canonical) {
                                    let mut ev: Vec<Span> = path
                                        .iter()
                                        .filter_map(|v| rc_bindings.get(v).copied())
                                        .collect();
                                    ev.extend(edge_spans.iter().copied());
                                    ev.push(*wspan);
                                    let cycle_desc = path.join(" -> ");
                                    emit(
                                        RC_REFERENCE_CYCLE,
                                        *wspan,
                                        Some(func_span),
                                        FindingAssessment::Misuse,
                                        format!(
                                            "Strong reference cycle ({cycle_desc} -> {start}) in `{fname}` survives local owners leaving scope; break the cycle with `Weak` (`Rc::downgrade`)."
                                        ),
                                        ev,
                                        CWES_MEMORY,
                                    );
                                }
                            } else if !path.contains(next) && path.len() < 8 {
                                let mut next_path = path.clone();
                                next_path.push(next.clone());
                                let mut next_spans = edge_spans.clone();
                                next_spans.push(*wspan);
                                stack.push((next.clone(), next_path, next_spans));
                            }
                        }
                    }
                }
            }
        }
    }
}
