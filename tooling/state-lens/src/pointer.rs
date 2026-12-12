use crate::annotations::nodes;
use crate::defect_support::{
    ancestor, args, assignment, base, callee, left, method, receiver, right, text,
};
use crate::model::{
    DocumentReport, Effect, Evidence, Finding, FindingAssessment, SignalTier, Span,
};
use crate::state::{EvidenceLevel, InvalidationStatus, Location, StateTrace, CONTRACT_VERSION};
use std::collections::{HashMap, HashSet};
use tree_sitter::Node;

pub(crate) const DEFECT: &str = "pointer-mismanagement";
pub(crate) const FAMILY: &str = "shared-state";
pub(crate) const RESOLUTION: &str = "pointer-relationship";

pub(crate) const MECH_FREED_OR_RELEASED: &str = "freed-or-released-storage";
pub(crate) const MECH_MISSING_REFERENT: &str = "missing-referent";
pub(crate) const MECH_STALE_OWNER_REF: &str = "stale-owner-reference";
pub(crate) const MECH_PARAM_REBINDING: &str = "parameter-rebinding";
pub(crate) const MECH_REUSED_BUFFER_VIEW: &str = "reused-buffer-view";

pub(crate) fn is_freed_or_released(finding: &Finding) -> bool {
    finding.defect == DEFECT && finding.mechanism.as_deref() == Some(MECH_FREED_OR_RELEASED)
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct BindingKey {
    span: Span,
}

fn binding_key(
    name: &str,
    at: Span,
    resolve: &impl Fn(&str, Span) -> Option<Span>,
) -> Option<BindingKey> {
    if name.is_empty() {
        return None;
    }
    resolve(name, at).map(|span| BindingKey { span })
}

#[allow(clippy::too_many_arguments)]
fn emit(
    report: &mut DocumentReport,
    trigger: Span,
    mechanism: &str,
    explanation: &str,
    origins: &[Span],
    invalidations: &[Span],
    uses: &[Span],
    assumptions: Vec<String>,
    related_cwes: &[&str],
) {
    let rule_id = format!("{}.{}.{}", report.language, FAMILY, DEFECT);
    if report.findings.iter().any(|f| {
        f.rule_id == rule_id && f.trigger == trigger && f.mechanism.as_deref() == Some(mechanism)
    }) {
        return;
    }
    let loc = |range: Span| Location {
        uri: report.uri.clone(),
        range,
    };
    let mut blast_radius: Vec<Span> = if uses.is_empty() {
        vec![trigger]
    } else {
        uses.to_vec()
    };
    blast_radius.sort_by_key(|s| (s.start, s.end));
    blast_radius.dedup();

    let mut evidence = Vec::new();
    let mut seen_ev = HashSet::new();
    for &span in origins
        .iter()
        .chain(invalidations.iter())
        .chain(std::iter::once(&trigger))
    {
        if span.start < span.end && seen_ev.insert(span) {
            evidence.push(Evidence {
                uri: report.uri.clone(),
                range: span,
                rule_id: rule_id.clone(),
            });
        }
    }

    let trace = StateTrace {
        contract_version: CONTRACT_VERSION,
        snapshot_id: String::new(),
        origin_operations: vec![],
        invalidation_status: InvalidationStatus::PotentiallyInvalidated,
        invalidating_operations: vec![],
        affected_operations: vec![],
        supporting_evidence: vec![],
        required_conditions: vec![],
        evidence_level: EvidenceLevel::CandidateRelationship,
        source_hash: report.source_hash.clone(),
        origins: origins.iter().copied().map(loc).collect(),
        invalidations: invalidations.iter().copied().map(loc).collect(),
        affected_uses: blast_radius.iter().copied().map(loc).collect(),
        required_condition: None,
        operations: vec![],
        edges: vec![],
        assumptions,
        requirement: None,
    };

    let func = report
        .functions
        .iter()
        .filter(|f| f.range.contains(trigger))
        .min_by_key(|f| f.range.len())
        .map(|f| f.range);

    report.findings.push(Finding {
        tier: SignalTier::ObservableState,
        assessment: FindingAssessment::Candidate,
        shared_state: None,
        state_trace: Some(trace),
        division_risk: None,
        rule_id,
        family: FAMILY.into(),
        compound: None,
        blast_radius,
        mechanism: Some(mechanism.into()),
        defect: DEFECT.into(),
        trigger,
        function: func,
        effect: Effect::StructuralSignal,
        origin: "direct".into(),
        resolution: RESOLUTION.into(),
        explanation: explanation.into(),
        related_cwes: related_cwes.iter().map(|s| (*s).into()).collect(),
        evidence,
        call_path: vec![],
    });
}

fn same_function(report: &DocumentReport, a: Span, b: Span) -> bool {
    let fa = report
        .functions
        .iter()
        .filter(|f| f.range.contains(a))
        .min_by_key(|f| f.range.len())
        .map(|f| f.range);
    let fb = report
        .functions
        .iter()
        .filter(|f| f.range.contains(b))
        .min_by_key(|f| f.range.len())
        .map(|f| f.range);
    fa == fb
}

fn strip_quotes(raw: &str) -> &str {
    raw.trim()
        .trim_matches(|c| c == '"' || c == '\'' || c == '`')
}

/// Find the latest assignment/declaration of `var_key` strictly before `before_byte`
/// in the same function. Returns the RHS node span if found.
fn latest_binding_origin(
    var_key: BindingKey,
    before_byte: usize,
    all: &[Node<'_>],
    source: &str,
    resolve: &impl Fn(&str, Span) -> Option<Span>,
) -> Option<Span> {
    let mut best: Option<Span> = None;
    for &node in all {
        if !assignment(node) || node.start_byte() >= before_byte {
            continue;
        }
        let Some(lhs) = left(node) else {
            continue;
        };
        let lhs_name = text(lhs, source).trim();
        if binding_key(lhs_name, Span::of(lhs), resolve) == Some(var_key) {
            best = Some(Span::of(node));
        }
    }
    best
}

/// Shared parameter-rebinding detector across Go, JavaScript, TypeScript, and Python.
fn analyze_parameter_rebinding(
    all: &[Node<'_>],
    source: &str,
    report: &mut DocumentReport,
    resolve: &impl Fn(&str, Span) -> Option<Span>,
) {
    let lang = report.language.as_str();
    if !matches!(lang, "go" | "javascript" | "typescript" | "python") {
        return;
    }

    // 1. Find helper functions that rebind one of their parameters (in Go, only pointer parameters).
    // Map: function name -> Vec<(param_index, param_span, rebind_span, returns_value)>
    struct ReboundParam {
        param_index: usize,
        param_span: Span,
        rebind_span: Span,
    }
    let mut helpers: HashMap<String, Vec<ReboundParam>> = HashMap::new();

    for &node in all {
        let is_fn = matches!(
            node.kind(),
            "function_declaration" | "function_definition" | "method_declaration"
        );
        if !is_fn {
            continue;
        }
        let Some(name_node) = node.child_by_field_name("name") else {
            continue;
        };
        let fn_name = text(name_node, source).trim().to_string();
        let Some(params_node) = node.child_by_field_name("parameters") else {
            continue;
        };
        let Some(body_node) = node.child_by_field_name("body") else {
            continue;
        };

        let mut param_list: Vec<(usize, String, Span)> = Vec::new();
        let mut cursor = params_node.walk();
        for (idx, child) in params_node.named_children(&mut cursor).enumerate() {
            match lang {
                "go" => {
                    if child.kind() == "parameter_declaration" {
                        let is_ptr = child
                            .child_by_field_name("type")
                            .is_some_and(|t| t.kind() == "pointer_type");
                        if is_ptr {
                            if let Some(id) = child.child_by_field_name("name") {
                                param_list.push((
                                    idx,
                                    text(id, source).trim().into(),
                                    Span::of(id),
                                ));
                            }
                        }
                    }
                }
                "javascript" | "python" => {
                    if child.kind() == "identifier" {
                        param_list.push((idx, text(child, source).trim().into(), Span::of(child)));
                    }
                }
                "typescript"
                    if child.kind() == "required_parameter"
                        || child.kind() == "optional_parameter" =>
                {
                    if let Some(pat) = child.child_by_field_name("pattern") {
                        if pat.kind() == "identifier" {
                            param_list.push((idx, text(pat, source).trim().into(), Span::of(pat)));
                        }
                    }
                }
                _ => {}
            }
        }
        if param_list.is_empty() {
            continue;
        }

        let body_nodes = nodes(body_node);
        for (param_index, param_name, param_span) in param_list {
            let pkey = binding_key(&param_name, param_span, resolve);
            // Check if the parameter is directly reassigned (`p = ...`) inside body.
            let mut rebind_span: Option<Span> = None;
            let mut returned_param = false;
            for &bn in &body_nodes {
                if matches!(
                    bn.kind(),
                    "assignment_statement" | "assignment_expression" | "assignment"
                ) {
                    if let Some(lhs) = left(bn) {
                        let lhs_id =
                            if lhs.kind() == "expression_list" && lhs.named_child_count() == 1 {
                                lhs.named_child(0).unwrap()
                            } else {
                                lhs
                            };
                        if lhs_id.kind() == "identifier"
                            && text(lhs_id, source).trim() == param_name
                            && (pkey.is_none()
                                || binding_key(&param_name, Span::of(lhs_id), resolve) == pkey)
                        {
                            rebind_span = Some(Span::of(bn));
                        }
                    }
                }
                if matches!(bn.kind(), "return_statement") && text(bn, source).contains(&param_name)
                {
                    returned_param = true;
                }
            }
            if let Some(rebind) = rebind_span {
                if !returned_param {
                    helpers
                        .entry(fn_name.clone())
                        .or_default()
                        .push(ReboundParam {
                            param_index,
                            param_span,
                            rebind_span: rebind,
                        });
                }
            }
        }
    }

    if helpers.is_empty() {
        return;
    }

    // 2. Find call sites to those helpers where the return value is NOT assigned back to the arg,
    //    and the caller observes the original argument after the call.
    for &node in all {
        if !matches!(node.kind(), "call_expression" | "call") {
            continue;
        }
        let Some(fn_node) = callee(node) else {
            continue;
        };
        if fn_node.kind() != "identifier" {
            continue;
        }
        let fn_name = text(fn_node, source).trim();
        let Some(rebound_params) = helpers.get(fn_name) else {
            continue;
        };
        let call_args = args(node);
        let call_span = Span::of(node);

        // If the call is on the RHS of an assignment to the same argument, it's repaired.
        let assigned_lhs_key = ancestor(
            node,
            &[
                "assignment_statement",
                "assignment_expression",
                "assignment",
                "short_var_declaration",
            ],
        )
        .filter(|a| right(*a).is_some_and(|r| Span::of(r).contains(call_span)))
        .and_then(|a| left(a))
        .and_then(|l| {
            let lnode = if l.kind() == "expression_list" && l.named_child_count() == 1 {
                l.named_child(0).unwrap()
            } else {
                l
            };
            binding_key(text(lnode, source).trim(), Span::of(lnode), resolve)
        });

        for rp in rebound_params {
            let Some(&arg_node) = call_args.get(rp.param_index) else {
                continue;
            };
            if arg_node.kind() != "identifier" {
                continue;
            }
            let arg_name = text(arg_node, source).trim();
            let Some(arg_key) = binding_key(arg_name, Span::of(arg_node), resolve) else {
                continue;
            };
            if assigned_lhs_key == Some(arg_key) {
                continue;
            }

            // Look for subsequent observations of `arg_key` in the same function after `call_span.end`.
            let mut uses: Vec<Span> = Vec::new();
            for &u in all {
                if u.start_byte() <= call_span.end || !same_function(report, call_span, Span::of(u))
                {
                    continue;
                }
                let is_obs = match u.kind() {
                    "selector_expression" => u.child_by_field_name("operand").is_some_and(|o| {
                        o.kind() == "identifier"
                            && binding_key(text(o, source).trim(), Span::of(o), resolve)
                                == Some(arg_key)
                    }),
                    "member_expression" | "attribute" => {
                        u.child_by_field_name("object").is_some_and(|o| {
                            o.kind() == "identifier"
                                && binding_key(text(o, source).trim(), Span::of(o), resolve)
                                    == Some(arg_key)
                        })
                    }
                    "subscript" | "subscript_expression" => u
                        .child_by_field_name("value")
                        .or_else(|| u.child_by_field_name("object"))
                        .is_some_and(|o| {
                            o.kind() == "identifier"
                                && binding_key(text(o, source).trim(), Span::of(o), resolve)
                                    == Some(arg_key)
                        }),
                    _ => false,
                };
                if is_obs {
                    // Check `arg_key` wasn't reassigned between call and observation.
                    let reassigned_between = all.iter().any(|a| {
                        assignment(*a)
                            && a.start_byte() > call_span.end
                            && a.start_byte() < u.start_byte()
                            && same_function(report, call_span, Span::of(*a))
                            && left(*a).is_some_and(|l| {
                                let ln = if l.kind() == "expression_list"
                                    && l.named_child_count() == 1
                                {
                                    l.named_child(0).unwrap()
                                } else {
                                    l
                                };
                                binding_key(text(ln, source).trim(), Span::of(ln), resolve)
                                    == Some(arg_key)
                            })
                    });
                    if !reassigned_between {
                        uses.push(Span::of(u));
                    }
                }
            }

            if !uses.is_empty() {
                let trigger = uses[0];
                emit(
                    report,
                    trigger,
                    MECH_PARAM_REBINDING,
                    "Helper rebinds its parameter locally; the caller continues observing its previous live object.",
                    &[rp.param_span, Span::of(arg_node)],
                    &[rp.rebind_span],
                    &uses,
                    vec![
                        "Resolved local helper call and lexical parameter rebinding; dynamic dispatch and reflection are not modeled.".into(),
                    ],
                    &["CWE-416"],
                );
            }
        }
    }
}

fn analyze_go(
    all: &[Node<'_>],
    source: &str,
    report: &mut DocumentReport,
    resolve: &impl Fn(&str, Span) -> Option<Span>,
) {
    // 1. Slice element pointer across append: `leader := &players[0]` -> `players = append(players, ...)` -> `leader.Score`
    struct SlicePtr {
        ptr_key: BindingKey,
        slice_key: BindingKey,
        origin_span: Span,
    }
    let mut slice_ptrs: Vec<SlicePtr> = Vec::new();
    for &node in all {
        if !matches!(
            node.kind(),
            "short_var_declaration" | "assignment_statement"
        ) {
            continue;
        }
        let Some(lhs) = left(node) else { continue };
        let Some(rhs) = right(node) else { continue };
        let lhs_id = if lhs.kind() == "expression_list" && lhs.named_child_count() == 1 {
            lhs.named_child(0).unwrap()
        } else {
            lhs
        };
        if lhs_id.kind() != "identifier" || rhs.kind() != "unary_expression" {
            continue;
        }
        if !text(rhs, source).trim_start().starts_with('&') {
            continue;
        }
        let Some(operand) = rhs.child_by_field_name("operand") else {
            continue;
        };
        if operand.kind() != "index_expression" {
            continue;
        }
        let Some(slice_node) = operand.child_by_field_name("operand") else {
            continue;
        };
        let Some(ptr_key) = binding_key(text(lhs_id, source).trim(), Span::of(lhs_id), resolve)
        else {
            continue;
        };
        let Some(slice_key) = binding_key(
            text(slice_node, source).trim(),
            Span::of(slice_node),
            resolve,
        ) else {
            continue;
        };
        slice_ptrs.push(SlicePtr {
            ptr_key,
            slice_key,
            origin_span: Span::of(rhs),
        });
    }

    for sp in &slice_ptrs {
        // Find `append(slice, ...)` after `sp.origin_span` in same function.
        let invalidations: Vec<Span> = all
            .iter()
            .filter(|n| {
                n.kind() == "call_expression"
                    && n.start_byte() > sp.origin_span.end
                    && same_function(report, sp.origin_span, Span::of(**n))
                    && callee(**n).is_some_and(|c| text(c, source).trim() == "append")
                    && args(**n).first().is_some_and(|a| {
                        binding_key(text(*a, source).trim(), Span::of(*a), resolve)
                            == Some(sp.slice_key)
                    })
            })
            .map(|n| Span::of(*n))
            .collect();
        if let Some(&inv_span) = invalidations.first() {
            let uses: Vec<Span> = all
                .iter()
                .filter(|n| {
                    n.start_byte() > inv_span.end
                        && same_function(report, sp.origin_span, Span::of(**n))
                        && (n.kind() == "selector_expression"
                            && n.child_by_field_name("operand").is_some_and(|o| {
                                binding_key(text(o, source).trim(), Span::of(o), resolve)
                                    == Some(sp.ptr_key)
                            })
                            || n.kind() == "unary_expression"
                                && text(**n, source).trim_start().starts_with('*')
                                && n.child_by_field_name("operand").is_some_and(|o| {
                                    binding_key(text(o, source).trim(), Span::of(o), resolve)
                                        == Some(sp.ptr_key)
                                }))
                })
                .filter(|u| {
                    // Check ptr wasn't reacquired after `inv_span` before `u`.
                    !all.iter().any(|a| {
                        matches!(a.kind(), "assignment_statement" | "short_var_declaration")
                            && a.start_byte() > inv_span.end
                            && a.start_byte() < u.start_byte()
                            && same_function(report, sp.origin_span, Span::of(*a))
                            && left(*a).is_some_and(|l| {
                                let ln = if l.kind() == "expression_list"
                                    && l.named_child_count() == 1
                                {
                                    l.named_child(0).unwrap()
                                } else {
                                    l
                                };
                                binding_key(text(ln, source).trim(), Span::of(ln), resolve)
                                    == Some(sp.ptr_key)
                            })
                    })
                })
                .map(|n| Span::of(*n))
                .collect();
            if !uses.is_empty() {
                emit(
                    report,
                    uses[0],
                    MECH_STALE_OWNER_REF,
                    "Slice append may reallocate the backing array while the saved element pointer keeps the old array alive in garbage-collected memory, so writes or reads through this pointer may not reflect the slice's current state.",
                    &[sp.origin_span],
                    &[inv_span],
                    &uses,
                    vec![
                        "Reallocation depends on runtime slice capacity; Go keeps the old backing array alive while referenced rather than freeing it.".into(),
                    ],
                    &["CWE-416"],
                );
            }
        }
    }

    // 2. Range-value address: `for _, acc := range accounts { ptr := &acc; ptr.Balance += 50 }`
    for &node in all {
        if node.kind() != "for_statement" {
            continue;
        }
        let mut cursor = node.walk();
        let Some(range_clause) = node
            .named_children(&mut cursor)
            .find(|c| c.kind() == "range_clause")
        else {
            continue;
        };
        let Some(lhs) = range_clause.child_by_field_name("left") else {
            continue;
        };
        // Value variable is the second identifier in `for _, v := range ...`
        let mut lcur = lhs.walk();
        let lhs_ids: Vec<Node<'_>> = lhs.named_children(&mut lcur).collect();
        let Some(&val_node) = lhs_ids.get(1) else {
            continue;
        };
        let val_name = text(val_node, source).trim();
        if val_node.kind() != "identifier" || val_name == "_" {
            continue;
        }
        let val_key = binding_key(val_name, Span::of(val_node), resolve);
        let Some(body) = node.child_by_field_name("body") else {
            continue;
        };
        let body_nodes = nodes(body);
        for &bn in &body_nodes {
            if !matches!(bn.kind(), "short_var_declaration" | "assignment_statement") {
                continue;
            }
            let Some(blhs) = left(bn) else { continue };
            let Some(brhs) = right(bn) else { continue };
            let blhs_id = if blhs.kind() == "expression_list" && blhs.named_child_count() == 1 {
                blhs.named_child(0).unwrap()
            } else {
                blhs
            };
            if blhs_id.kind() != "identifier" || brhs.kind() != "unary_expression" {
                continue;
            }
            if !text(brhs, source).trim_start().starts_with('&') {
                continue;
            }
            let Some(addr_target) = brhs.child_by_field_name("operand") else {
                continue;
            };
            if addr_target.kind() != "identifier"
                || text(addr_target, source).trim() != val_name
                || binding_key(val_name, Span::of(addr_target), resolve) != val_key
            {
                continue;
            }
            let Some(ptr_key) =
                binding_key(text(blhs_id, source).trim(), Span::of(blhs_id), resolve)
            else {
                continue;
            };
            let uses: Vec<Span> = body_nodes
                .iter()
                .filter(|u| {
                    u.start_byte() > bn.end_byte()
                        && u.kind() == "selector_expression"
                        && u.child_by_field_name("operand").is_some_and(|o| {
                            binding_key(text(o, source).trim(), Span::of(o), resolve)
                                == Some(ptr_key)
                        })
                })
                .map(|u| Span::of(*u))
                .collect();
            if !uses.is_empty() {
                emit(
                    report,
                    uses[0],
                    MECH_STALE_OWNER_REF,
                    "Pointer refers to the range loop's per-iteration value copy; updates do not modify the underlying slice element.",
                    &[Span::of(brhs)],
                    &[Span::of(val_node)],
                    &uses,
                    vec![
                        "Range iteration copies each element value into the loop variable; taking its address does not alias the slice storage.".into(),
                    ],
                    &["CWE-416"],
                );
            }
        }
    }

    // 3. Unchecked nil pointer from map lookup: `users[id].Name`
    // Detect map-typed bindings (`map[...] *T`).
    let mut ptr_maps: HashSet<BindingKey> = HashSet::new();
    for &node in all {
        if node.kind() == "parameter_declaration" {
            if let Some(ty) = node.child_by_field_name("type") {
                let ty_text = text(ty, source);
                if ty_text.starts_with("map[") && ty_text.contains('*') {
                    if let Some(id) = node.child_by_field_name("name") {
                        if let Some(k) = binding_key(text(id, source).trim(), Span::of(id), resolve)
                        {
                            ptr_maps.insert(k);
                        }
                    }
                }
            }
        } else if matches!(node.kind(), "short_var_declaration" | "var_spec") {
            let rhs_text = right(node).map(|r| text(r, source)).unwrap_or("");
            if rhs_text.contains("map[") && rhs_text.contains('*') {
                if let Some(l) = left(node) {
                    let lid = if l.kind() == "expression_list" && l.named_child_count() == 1 {
                        l.named_child(0).unwrap()
                    } else {
                        l
                    };
                    if let Some(k) = binding_key(text(lid, source).trim(), Span::of(lid), resolve) {
                        ptr_maps.insert(k);
                    }
                }
            }
        }
    }

    for &node in all {
        if node.kind() != "selector_expression" {
            continue;
        }
        let Some(op) = node.child_by_field_name("operand") else {
            continue;
        };
        if op.kind() == "index_expression" {
            let Some(map_node) = op.child_by_field_name("operand") else {
                continue;
            };
            if let Some(mk) =
                binding_key(text(map_node, source).trim(), Span::of(map_node), resolve)
            {
                if ptr_maps.contains(&mk) {
                    emit(
                        report,
                        Span::of(node),
                        MECH_MISSING_REFERENT,
                        "Unchecked dereference of a pointer map lookup; an absent key yields nil and panics.",
                        &[Span::of(op)],
                        &[Span::of(op)],
                        &[Span::of(node)],
                        vec![
                            "Key presence is not guaranteed statically; guard with a nil or comma-ok check before dereferencing.".into(),
                        ],
                        &["CWE-476"],
                    );
                }
            }
        }
    }

    // 4. Ring-slot pointer reuse: method returning `&r.slots[...]` called multiple times
    //    before the earlier returned pointer is read.
    let mut slot_returning_methods: HashMap<String, Span> = HashMap::new();
    for &node in all {
        if node.kind() != "method_declaration" {
            continue;
        }
        let Some(name_node) = node.child_by_field_name("name") else {
            continue;
        };
        let Some(body) = node.child_by_field_name("body") else {
            continue;
        };
        let body_nodes = nodes(body);
        // Collect local bindings initialized to `&r.field[...]`
        let mut slot_vars: HashSet<String> = HashSet::new();
        for &bn in &body_nodes {
            if matches!(bn.kind(), "short_var_declaration" | "assignment_statement") {
                if let (Some(l), Some(r)) = (left(bn), right(bn)) {
                    let lid = if l.kind() == "expression_list" && l.named_child_count() == 1 {
                        l.named_child(0).unwrap()
                    } else {
                        l
                    };
                    if lid.kind() == "identifier"
                        && r.kind() == "unary_expression"
                        && text(r, source).trim_start().starts_with('&')
                        && r.child_by_field_name("operand")
                            .is_some_and(|op| op.kind() == "index_expression")
                    {
                        slot_vars.insert(text(lid, source).trim().into());
                    }
                }
            }
        }
        for &bn in &body_nodes {
            if bn.kind() == "return_statement" {
                let ret_expr = bn.named_child(0).map(|n| {
                    if n.kind() == "expression_list" && n.named_child_count() == 1 {
                        n.named_child(0).unwrap()
                    } else {
                        n
                    }
                });
                let returns_slot = ret_expr.is_some_and(|expr| {
                    (expr.kind() == "unary_expression"
                        && text(expr, source).trim_start().starts_with('&')
                        && expr
                            .child_by_field_name("operand")
                            .is_some_and(|op| op.kind() == "index_expression"))
                        || (expr.kind() == "identifier"
                            && slot_vars.contains(text(expr, source).trim()))
                });
                if returns_slot {
                    slot_returning_methods
                        .insert(text(name_node, source).trim().into(), Span::of(bn));
                }
            }
        }
    }

    if !slot_returning_methods.is_empty() {
        for &node in all {
            if !matches!(
                node.kind(),
                "short_var_declaration" | "assignment_statement"
            ) {
                continue;
            }
            let Some(lhs) = left(node) else { continue };
            let Some(rhs) = right(node) else { continue };
            let lhs_id = if lhs.kind() == "expression_list" && lhs.named_child_count() == 1 {
                lhs.named_child(0).unwrap()
            } else {
                lhs
            };
            if lhs_id.kind() != "identifier" || rhs.kind() != "call_expression" {
                continue;
            }
            let mname = method(rhs, source);
            let Some(&ret_span) = slot_returning_methods.get(mname) else {
                continue;
            };
            let Some(recv) = receiver(rhs) else { continue };
            let Some(recv_key) = binding_key(text(recv, source).trim(), Span::of(recv), resolve)
            else {
                continue;
            };
            let Some(ptr_key) = binding_key(text(lhs_id, source).trim(), Span::of(lhs_id), resolve)
            else {
                continue;
            };
            // Later calls to the same method on the same receiver
            let later_calls: Vec<Span> = all
                .iter()
                .filter(|c| {
                    c.kind() == "call_expression"
                        && c.start_byte() > rhs.end_byte()
                        && same_function(report, Span::of(rhs), Span::of(**c))
                        && method(**c, source) == mname
                        && receiver(**c).is_some_and(|r| {
                            binding_key(text(r, source).trim(), Span::of(r), resolve)
                                == Some(recv_key)
                        })
                })
                .map(|c| Span::of(*c))
                .collect();
            if let Some(&last_overwrite) = later_calls.last() {
                let uses: Vec<Span> = all
                    .iter()
                    .filter(|u| {
                        u.start_byte() > last_overwrite.end
                            && same_function(report, Span::of(rhs), Span::of(**u))
                            && u.kind() == "selector_expression"
                            && u.child_by_field_name("operand").is_some_and(|o| {
                                binding_key(text(o, source).trim(), Span::of(o), resolve)
                                    == Some(ptr_key)
                            })
                    })
                    .map(|u| Span::of(*u))
                    .collect();
                if !uses.is_empty() {
                    emit(
                        report,
                        uses[0],
                        MECH_REUSED_BUFFER_VIEW,
                        "Pointer into a reusable slot is read after subsequent overwrites on the same container.",
                        &[Span::of(rhs), ret_span],
                        &[last_overwrite],
                        &uses,
                        vec![
                            "Slot wrap-around depends on container capacity and overwrite count.".into(),
                        ],
                        &["CWE-416"],
                    );
                }
            }
        }
    }
}

fn analyze_rust(
    all: &[Node<'_>],
    source: &str,
    report: &mut DocumentReport,
    resolve: &impl Fn(&str, Span) -> Option<Span>,
) {
    // 1. Raw pointer into Vec across push/resize -> unsafe dereference `*ptr`
    for &node in all {
        if node.kind() != "let_declaration" {
            continue;
        }
        let Some(pat) = node.child_by_field_name("pattern") else {
            continue;
        };
        let Some(val) = node.child_by_field_name("value") else {
            continue;
        };
        let is_raw_type = node
            .child_by_field_name("type")
            .is_some_and(|t| t.kind() == "pointer_type");
        let val_text = text(val, source);
        let is_as_ptr = val_text.contains(".as_ptr()") || val_text.contains(".as_mut_ptr()");
        if !is_raw_type && !is_as_ptr {
            continue;
        }
        let ptr_name = text(pat, source).trim().trim_start_matches("mut ").trim();
        let Some(ptr_key) = binding_key(ptr_name, Span::of(pat), resolve) else {
            continue;
        };
        // Extract target Vec binding from `&vec[0]` or `vec.as_ptr()`
        let vec_name = if let Some(rest) = val_text.trim().strip_prefix('&') {
            rest.trim_start_matches("mut ")
                .split(['[', '.'])
                .next()
                .unwrap_or("")
                .trim()
        } else {
            base(val, source)
        };
        let Some(vec_key) = binding_key(vec_name, Span::of(val), resolve) else {
            continue;
        };
        // Look for mutating reallocating call (`push`, `resize`, `reserve`, `clear`, `extend`) on `vec_key`
        let invalidations: Vec<Span> = all
            .iter()
            .filter(|c| {
                c.kind() == "call_expression"
                    && c.start_byte() > node.end_byte()
                    && same_function(report, Span::of(node), Span::of(**c))
                    && matches!(
                        method(**c, source),
                        "push" | "resize" | "reserve" | "clear" | "extend"
                    )
                    && receiver(**c).is_some_and(|r| {
                        binding_key(base(r, source), Span::of(r), resolve) == Some(vec_key)
                    })
            })
            .map(|c| Span::of(*c))
            .collect();
        if let Some(&inv_span) = invalidations.first() {
            let uses: Vec<Span> = all
                .iter()
                .filter(|u| {
                    u.kind() == "unary_expression"
                        && u.start_byte() > inv_span.end
                        && same_function(report, Span::of(node), Span::of(**u))
                        && text(**u, source).trim_start().starts_with('*')
                        && u.named_child(0).is_some_and(|inner| {
                            binding_key(text(inner, source).trim(), Span::of(inner), resolve)
                                == Some(ptr_key)
                        })
                })
                .map(|u| Span::of(*u))
                .collect();
            if !uses.is_empty() {
                emit(
                    report,
                    uses[0],
                    MECH_FREED_OR_RELEASED,
                    "Raw pointer into a collection is dereferenced after a reallocating mutation may have freed the old buffer.",
                    &[Span::of(val)],
                    &[inv_span],
                    &uses,
                    vec![
                        "Reallocation depends on Vec capacity; dereferencing a raw pointer to freed storage is undefined behavior.".into(),
                    ],
                    &["CWE-416"],
                );
            }
        }
    }

    // 2. Double-free via Box::from_raw: helper calling `Box::from_raw(param)` invoked twice on same handle,
    //    or direct `Box::from_raw(handle)` called twice on same handle.
    let mut from_raw_helpers: HashMap<String, (usize, Span)> = HashMap::new();
    for &node in all {
        if node.kind() != "function_item" {
            continue;
        }
        let Some(name_node) = node.child_by_field_name("name") else {
            continue;
        };
        let Some(params_node) = node.child_by_field_name("parameters") else {
            continue;
        };
        let Some(body) = node.child_by_field_name("body") else {
            continue;
        };
        let mut pcur = params_node.walk();
        let params: Vec<(usize, String)> = params_node
            .named_children(&mut pcur)
            .enumerate()
            .filter_map(|(i, p)| {
                let pat = p.child_by_field_name("pattern")?;
                Some((
                    i,
                    text(pat, source)
                        .trim()
                        .trim_start_matches("mut ")
                        .trim()
                        .into(),
                ))
            })
            .collect();
        for &bn in &nodes(body) {
            if bn.kind() == "call_expression" && method(bn, source) == "from_raw" {
                let cargs = args(bn);
                if let Some(&first_arg) = cargs.first() {
                    let aname = text(first_arg, source).trim();
                    if let Some((idx, _)) = params.iter().find(|(_, pn)| pn == aname) {
                        from_raw_helpers
                            .insert(text(name_node, source).trim().into(), (*idx, Span::of(bn)));
                    }
                }
            }
        }
    }

    let mut freed_handles: HashMap<BindingKey, Vec<(Span, Span)>> = HashMap::new();
    for &node in all {
        if node.kind() != "call_expression" {
            continue;
        }
        let Some(fn_node) = callee(node) else {
            continue;
        };
        let fn_txt = text(fn_node, source).trim();
        let call_args = args(node);
        if method(node, source) == "from_raw" {
            if let Some(&arg0) = call_args.first() {
                if let Some(hk) = binding_key(text(arg0, source).trim(), Span::of(arg0), resolve) {
                    freed_handles
                        .entry(hk)
                        .or_default()
                        .push((Span::of(node), Span::of(node)));
                }
            }
        } else if let Some(&(pidx, from_raw_span)) = from_raw_helpers.get(fn_txt) {
            if let Some(&arg_i) = call_args.get(pidx) {
                if let Some(hk) = binding_key(text(arg_i, source).trim(), Span::of(arg_i), resolve)
                {
                    freed_handles
                        .entry(hk)
                        .or_default()
                        .push((Span::of(node), from_raw_span));
                }
            }
        }
    }
    for (_hk, sites) in freed_handles {
        if sites.len() >= 2 {
            let (first_call, from_raw_span) = sites[0];
            let (second_call, _) = sites[1];
            if same_function(report, first_call, second_call) {
                let uses: Vec<Span> = sites[1..].iter().map(|(c, _)| *c).collect();
                emit(
                    report,
                    second_call,
                    MECH_FREED_OR_RELEASED,
                    "Raw handle is reclaimed with Box::from_raw more than once, causing a double-free.",
                    &[first_call, from_raw_span],
                    &[first_call],
                    &uses,
                    vec![
                        "Raw pointer ownership reconstruction bypasses Rust's borrow checker; repeated reclamation frees the same allocation twice.".into(),
                    ],
                    &["CWE-415", "CWE-416"],
                );
            }
        }
    }

    // 3. Stale Rc handle after map entry replacement:
    //    `let handle = Rc::clone(registry.get("primary")...); registry.insert("primary", ...); *handle.borrow_mut() = ...;`
    struct MapHandle {
        handle_key: BindingKey,
        map_key: BindingKey,
        key_lit: String,
        origin_span: Span,
    }
    let mut map_handles: Vec<MapHandle> = Vec::new();
    for &node in all {
        if node.kind() != "let_declaration" {
            continue;
        }
        let Some(pat) = node.child_by_field_name("pattern") else {
            continue;
        };
        let Some(val) = node.child_by_field_name("value") else {
            continue;
        };
        let handle_name = text(pat, source).trim().trim_start_matches("mut ").trim();
        if handle_name.starts_with('_') {
            continue;
        }
        let Some(handle_key) = binding_key(handle_name, Span::of(pat), resolve) else {
            continue;
        };
        // Find a `.get(key)` call inside `val`
        let get_call = nodes(val)
            .into_iter()
            .find(|n| n.kind() == "call_expression" && method(*n, source) == "get");
        let Some(gc) = get_call else { continue };
        let Some(map_recv) = receiver(gc) else {
            continue;
        };
        let Some(map_key) = binding_key(base(map_recv, source), Span::of(map_recv), resolve) else {
            continue;
        };
        let gc_args = args(gc);
        let Some(&key_arg) = gc_args.first() else {
            continue;
        };
        let key_lit = strip_quotes(text(key_arg, source)).to_string();
        map_handles.push(MapHandle {
            handle_key,
            map_key,
            key_lit,
            origin_span: Span::of(val),
        });
    }

    for mh in &map_handles {
        let replaces: Vec<Span> = all
            .iter()
            .filter(|c| {
                c.kind() == "call_expression"
                    && c.start_byte() > mh.origin_span.end
                    && same_function(report, mh.origin_span, Span::of(**c))
                    && matches!(method(**c, source), "insert" | "remove" | "clear")
                    && receiver(**c).is_some_and(|r| {
                        binding_key(base(r, source), Span::of(r), resolve) == Some(mh.map_key)
                    })
                    && (method(**c, source) == "clear"
                        || args(**c)
                            .first()
                            .is_some_and(|k| strip_quotes(text(*k, source)) == mh.key_lit))
            })
            .map(|c| Span::of(*c))
            .collect();
        if let Some(&inv_span) = replaces.first() {
            let uses: Vec<Span> = all
                .iter()
                .filter(|u| {
                    u.kind() == "call_expression"
                        && u.start_byte() > inv_span.end
                        && same_function(report, mh.origin_span, Span::of(**u))
                        && matches!(method(**u, source), "borrow_mut" | "borrow")
                        && receiver(**u).is_some_and(|r| {
                            binding_key(base(r, source), Span::of(r), resolve)
                                == Some(mh.handle_key)
                        })
                })
                .filter(|u| {
                    // Check handle wasn't reacquired after `inv_span`
                    latest_binding_origin(mh.handle_key, u.start_byte(), all, source, resolve)
                        .is_none_or(|s| s.start <= inv_span.start)
                })
                .map(|u| Span::of(*u))
                .collect();
            if !uses.is_empty() {
                emit(
                    report,
                    uses[0],
                    MECH_STALE_OWNER_REF,
                    "Saved Rc handle is used after the registry replaced the entry; the operation targets the retired live record.",
                    &[mh.origin_span],
                    &[inv_span],
                    &uses,
                    vec![
                        "Rc keeps the retired object alive in memory, but it no longer represents the map's current entry for this key.".into(),
                    ],
                    &["CWE-416"],
                );
            }
        }
    }

    // 4. Weak handle after strong owner drops: `Rc::downgrade(&owner)` -> `drop(owner)` -> `.upgrade()`
    struct WeakHandle {
        owner_key: BindingKey,
        holder_key: BindingKey,
        origin_span: Span,
    }
    let mut weak_handles: Vec<WeakHandle> = Vec::new();
    for &node in all {
        if node.kind() != "call_expression" || method(node, source) != "downgrade" {
            continue;
        }
        let cargs = args(node);
        let Some(&arg0) = cargs.first() else {
            continue;
        };
        let owner_name = text(arg0, source).trim().trim_start_matches('&').trim();
        let Some(owner_key) = binding_key(owner_name, Span::of(arg0), resolve) else {
            continue;
        };
        // Find enclosing `let` binding (e.g. `let job = Job { payload: Rc::downgrade(&owner) };` or `let w = Rc::downgrade(&owner);`)
        let Some(let_decl) = ancestor(node, &["let_declaration"]) else {
            continue;
        };
        let Some(pat) = let_decl.child_by_field_name("pattern") else {
            continue;
        };
        let holder_name = text(pat, source).trim().trim_start_matches("mut ").trim();
        let Some(holder_key) = binding_key(holder_name, Span::of(pat), resolve) else {
            continue;
        };
        weak_handles.push(WeakHandle {
            owner_key,
            holder_key,
            origin_span: Span::of(node),
        });
    }

    for wh in &weak_handles {
        // Check if another strong `Rc::clone(&owner)` was retained in the same scope before drop
        let drops: Vec<Span> = all
            .iter()
            .filter(|c| {
                c.kind() == "call_expression"
                    && c.start_byte() > wh.origin_span.end
                    && same_function(report, wh.origin_span, Span::of(**c))
                    && callee(**c).is_some_and(|f| text(f, source).trim() == "drop")
                    && args(**c).first().is_some_and(|a| {
                        binding_key(text(*a, source).trim(), Span::of(*a), resolve)
                            == Some(wh.owner_key)
                    })
            })
            .map(|c| Span::of(*c))
            .collect();
        if let Some(&drop_span) = drops.first() {
            let strong_clone_retained = all.iter().any(|c| {
                c.kind() == "call_expression"
                    && c.start_byte() < drop_span.start
                    && same_function(report, wh.origin_span, Span::of(*c))
                    && method(*c, source) == "clone"
                    && args(*c).first().is_some_and(|a| {
                        let an = text(*a, source).trim().trim_start_matches('&').trim();
                        binding_key(an, Span::of(*a), resolve) == Some(wh.owner_key)
                    })
            });
            if strong_clone_retained {
                continue;
            }
            let uses: Vec<Span> = all
                .iter()
                .filter(|u| {
                    u.kind() == "call_expression"
                        && u.start_byte() > drop_span.end
                        && same_function(report, wh.origin_span, Span::of(**u))
                        && method(**u, source) == "upgrade"
                        && receiver(**u).is_some_and(|r| {
                            binding_key(base(r, source), Span::of(r), resolve)
                                == Some(wh.holder_key)
                        })
                })
                .map(|u| Span::of(*u))
                .collect();
            if !uses.is_empty() {
                emit(
                    report,
                    uses[0],
                    MECH_MISSING_REFERENT,
                    "Weak handle is upgraded after the strong owner was dropped; the referent is no longer alive.",
                    &[wh.origin_span],
                    &[drop_span],
                    &uses,
                    vec![
                        "Assumes no other strong Rc clone outlives the dropped owner.".into(),
                    ],
                    &["CWE-476"],
                );
            }
        }
    }
}

fn analyze_js_ts(
    all: &[Node<'_>],
    source: &str,
    report: &mut DocumentReport,
    resolve: &impl Fn(&str, Span) -> Option<Span>,
) {
    // Track views aliasing an underlying buffer:
    //   `view_key -> (storage_key, origin_span)`
    let mut buffer_aliases: HashMap<BindingKey, (BindingKey, Span)> = HashMap::new();
    for &node in all {
        if node.kind() != "variable_declarator" {
            continue;
        }
        let Some(lhs) = left(node) else { continue };
        let Some(rhs) = right(node) else { continue };
        if lhs.kind() != "identifier" {
            continue;
        }
        let Some(view_key) = binding_key(text(lhs, source).trim(), Span::of(lhs), resolve) else {
            continue;
        };
        if rhs.kind() == "new_expression" {
            let ctor = callee(rhs).map(|c| text(c, source).trim()).unwrap_or("");
            if matches!(
                ctor,
                "DataView"
                    | "Uint8Array"
                    | "Int8Array"
                    | "Uint16Array"
                    | "Int16Array"
                    | "Uint32Array"
                    | "Int32Array"
                    | "Float32Array"
                    | "Float64Array"
                    | "BigInt64Array"
                    | "BigUint64Array"
            ) {
                if let Some(&arg0) = args(rhs).first() {
                    if let Some(buf_key) = binding_key(base(arg0, source), Span::of(arg0), resolve)
                    {
                        // Resolve transitively if `arg0` is itself a view over a buffer
                        let root_storage = buffer_aliases
                            .get(&buf_key)
                            .map(|(s, _)| *s)
                            .unwrap_or(buf_key);
                        buffer_aliases.insert(view_key, (root_storage, Span::of(rhs)));
                    }
                }
            }
        } else if rhs.kind() == "call_expression" && method(rhs, source) == "subarray" {
            // Note: `.slice(...)` creates an owned copy and is intentionally NOT added here!
            if let Some(recv) = receiver(rhs) {
                if let Some(buf_key) = binding_key(base(recv, source), Span::of(recv), resolve) {
                    let root_storage = buffer_aliases
                        .get(&buf_key)
                        .map(|(s, _)| *s)
                        .unwrap_or(buf_key);
                    buffer_aliases.insert(view_key, (root_storage, Span::of(rhs)));
                }
            }
        }
    }

    // 1. Detached ArrayBuffer: `structuredClone(..., { transfer: [buf] })` -> use of view over `buf`
    //    Also handle helper wrapping `structuredClone(buffer, { transfer: [buffer] })`.
    let mut transfer_helpers: HashMap<String, (usize, Span)> = HashMap::new();
    for &node in all {
        if !matches!(
            node.kind(),
            "function_declaration" | "arrow_function" | "function_expression"
        ) {
            continue;
        }
        let Some(name_node) = node.child_by_field_name("name") else {
            continue;
        };
        let Some(params_node) = node.child_by_field_name("parameters") else {
            continue;
        };
        let Some(body) = node.child_by_field_name("body") else {
            continue;
        };
        let mut pcur = params_node.walk();
        let params: Vec<(usize, String)> = params_node
            .named_children(&mut pcur)
            .enumerate()
            .filter_map(|(i, p)| {
                let id = if p.kind() == "identifier" {
                    p
                } else {
                    p.child_by_field_name("pattern")?
                };
                Some((i, text(id, source).trim().into()))
            })
            .collect();
        for &bn in &nodes(body) {
            if bn.kind() == "call_expression"
                && callee(bn).is_some_and(|c| text(c, source).trim() == "structuredClone")
            {
                let cargs = args(bn);
                if cargs.len() >= 2 && text(cargs[1], source).contains("transfer") {
                    for (idx, pname) in &params {
                        if text(cargs[1], source).contains(pname.as_str()) {
                            transfer_helpers.insert(
                                text(name_node, source).trim().into(),
                                (*idx, Span::of(bn)),
                            );
                        }
                    }
                }
            }
        }
    }

    for &node in all {
        if node.kind() != "call_expression" {
            continue;
        }
        let Some(fn_node) = callee(node) else {
            continue;
        };
        let fn_txt = text(fn_node, source).trim();
        let cargs = args(node);

        let detached_storage: Option<(BindingKey, Span)> = if fn_txt == "structuredClone"
            && cargs.len() >= 2
            && text(cargs[1], source).contains("transfer")
        {
            cargs.first().and_then(|a| {
                binding_key(base(*a, source), Span::of(*a), resolve).map(|k| (k, Span::of(node)))
            })
        } else if let Some(&(pidx, transfer_span)) = transfer_helpers.get(fn_txt) {
            cargs.get(pidx).and_then(|a| {
                binding_key(base(*a, source), Span::of(*a), resolve).map(|k| (k, transfer_span))
            })
        } else {
            None
        };

        if let Some((storage_key, inv_detail)) = detached_storage {
            let root_storage = buffer_aliases
                .get(&storage_key)
                .map(|(s, _)| *s)
                .unwrap_or(storage_key);
            let call_span = Span::of(node);

            // Find views aliasing `root_storage` (or `storage_key` itself) used after `call_span.end`.
            let uses: Vec<Span> = all
                .iter()
                .filter(|u| {
                    u.kind() == "call_expression"
                        && u.start_byte() > call_span.end
                        && same_function(report, call_span, Span::of(**u))
                        && receiver(**u).is_some_and(|r| {
                            binding_key(base(r, source), Span::of(r), resolve).is_some_and(|rk| {
                                rk == root_storage
                                    || buffer_aliases
                                        .get(&rk)
                                        .is_some_and(|(s, _)| *s == root_storage)
                            })
                        })
                })
                .map(|u| Span::of(*u))
                .collect();
            if !uses.is_empty() {
                let mut origins = vec![call_span];
                if let Some(&(_, orig_span)) =
                    buffer_aliases.values().find(|(s, _)| *s == root_storage)
                {
                    origins.insert(0, orig_span);
                }
                emit(
                    report,
                    uses[0],
                    MECH_FREED_OR_RELEASED,
                    "ArrayBuffer was detached by transfer before this view was consumed.",
                    &origins,
                    &[call_span, inv_detail],
                    &uses,
                    vec![
                        "Transferring an ArrayBuffer detaches all views aliasing that buffer."
                            .into(),
                    ],
                    &["CWE-416"],
                );
            }
        }
    }

    // 2. Reused buffer view: retained `subarray` or `DataView` over buffer written (`set`/`fill`/`copyWithin`)
    //    before the retained view is consumed.
    for (&view_key, &(storage_key, origin_span)) in &buffer_aliases {
        // Find writes to `storage_key` or any sibling view aliasing `storage_key` after `origin_span.end`
        let writes: Vec<Span> = all
            .iter()
            .filter(|w| {
                w.kind() == "call_expression"
                    && w.start_byte() > origin_span.end
                    && same_function(report, origin_span, Span::of(**w))
                    && matches!(method(**w, source), "set" | "fill" | "copyWithin")
                    && receiver(**w).is_some_and(|r| {
                        binding_key(base(r, source), Span::of(r), resolve).is_some_and(|rk| {
                            rk == storage_key
                                || (rk != view_key
                                    && buffer_aliases
                                        .get(&rk)
                                        .is_some_and(|(s, _)| *s == storage_key))
                        })
                    })
            })
            .map(|w| Span::of(*w))
            .collect();
        if let Some(&write_span) = writes.first() {
            // Find reads/consumptions of `view_key` after `write_span.end`
            let uses: Vec<Span> = all
                .iter()
                .filter(|u| {
                    u.start_byte() > write_span.end
                        && same_function(report, origin_span, Span::of(**u))
                        && (u.kind() == "call_expression"
                            && receiver(**u).is_some_and(|r| {
                                binding_key(base(r, source), Span::of(r), resolve) == Some(view_key)
                            })
                            || u.kind() == "call_expression"
                                && args(**u).iter().any(|a| {
                                    a.kind() == "identifier"
                                        && binding_key(
                                            text(*a, source).trim(),
                                            Span::of(*a),
                                            resolve,
                                        ) == Some(view_key)
                                })
                            || u.kind() == "subscript_expression"
                                && u.child_by_field_name("object").is_some_and(|o| {
                                    binding_key(base(o, source), Span::of(o), resolve)
                                        == Some(view_key)
                                }))
                })
                .map(|u| Span::of(*u))
                .collect();
            if !uses.is_empty() {
                emit(
                    report,
                    uses[0],
                    MECH_REUSED_BUFFER_VIEW,
                    "Retained view shares storage with a buffer that is overwritten before the view is consumed.",
                    &[origin_span],
                    &[write_span],
                    &uses,
                    vec![
                        "TypedArray.subarray and DataView alias the underlying ArrayBuffer; snapshot with slice() to isolate retained bytes.".into(),
                    ],
                    &["CWE-416"],
                );
            }
        }
    }

    // 3. Stale owner reference:
    //    (a) `const editor = registry.get("job-1"); registry.set("job-1", ...); editor.status = ...;`
    //    (b) `const cartPanel = store.cart; clearCart(); cartPanel.items.push(...);` where `store.cart = ...`
    // Collect helper functions that replace `owner.prop = ...`
    let mut prop_replacing_helpers: HashMap<String, Vec<(BindingKey, String, Span)>> =
        HashMap::new();
    for &node in all {
        if !matches!(node.kind(), "function_declaration") {
            continue;
        }
        let Some(name_node) = node.child_by_field_name("name") else {
            continue;
        };
        let Some(body) = node.child_by_field_name("body") else {
            continue;
        };
        for &bn in &nodes(body) {
            if bn.kind() == "assignment_expression" {
                if let Some(lhs) = left(bn) {
                    if lhs.kind() == "member_expression" {
                        if let (Some(obj), Some(prop)) = (
                            lhs.child_by_field_name("object"),
                            lhs.child_by_field_name("property"),
                        ) {
                            if obj.kind() == "identifier" {
                                if let Some(ok) =
                                    binding_key(text(obj, source).trim(), Span::of(obj), resolve)
                                {
                                    prop_replacing_helpers
                                        .entry(text(name_node, source).trim().into())
                                        .or_default()
                                        .push((ok, text(prop, source).trim().into(), Span::of(bn)));
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    for &node in all {
        if node.kind() != "variable_declarator" {
            continue;
        }
        let Some(lhs) = left(node) else { continue };
        let Some(rhs) = right(node) else { continue };
        if lhs.kind() != "identifier" {
            continue;
        }
        let Some(saved_key) = binding_key(text(lhs, source).trim(), Span::of(lhs), resolve) else {
            continue;
        };
        let origin_span = Span::of(rhs);

        // Case (a): Map.get(key)
        if rhs.kind() == "call_expression" && method(rhs, source) == "get" {
            if let (Some(map_recv), Some(&key_arg)) = (receiver(rhs), args(rhs).first()) {
                if let Some(map_key) =
                    binding_key(base(map_recv, source), Span::of(map_recv), resolve)
                {
                    let key_lit = strip_quotes(text(key_arg, source)).to_string();
                    let replaces: Vec<Span> = all
                        .iter()
                        .filter(|c| {
                            c.kind() == "call_expression"
                                && c.start_byte() > origin_span.end
                                && same_function(report, origin_span, Span::of(**c))
                                && matches!(method(**c, source), "set" | "delete" | "clear")
                                && receiver(**c).is_some_and(|r| {
                                    binding_key(base(r, source), Span::of(r), resolve)
                                        == Some(map_key)
                                })
                                && (method(**c, source) == "clear"
                                    || args(**c)
                                        .first()
                                        .is_some_and(|k| strip_quotes(text(*k, source)) == key_lit))
                        })
                        .map(|c| Span::of(*c))
                        .collect();
                    if let Some(&inv_span) = replaces.first() {
                        let uses: Vec<Span> = all
                            .iter()
                            .filter(|u| {
                                u.start_byte() > inv_span.end
                                    && same_function(report, origin_span, Span::of(**u))
                                    && u.kind() == "member_expression"
                                    && u.child_by_field_name("object").is_some_and(|o| {
                                        o.kind() == "identifier"
                                            && binding_key(
                                                text(o, source).trim(),
                                                Span::of(o),
                                                resolve,
                                            ) == Some(saved_key)
                                    })
                            })
                            .filter(|u| {
                                latest_binding_origin(
                                    saved_key,
                                    u.start_byte(),
                                    all,
                                    source,
                                    resolve,
                                )
                                .is_none_or(|s| s.start <= inv_span.start)
                            })
                            .map(|u| Span::of(*u))
                            .collect();
                        if !uses.is_empty() {
                            emit(
                                report,
                                uses[0],
                                MECH_STALE_OWNER_REF,
                                "Saved Map entry reference is used after the entry was replaced; changes target the retired live object.",
                                &[origin_span],
                                &[inv_span],
                                &uses,
                                vec![
                                    "Replacing a Map entry leaves previously acquired references pointing to the retired object.".into(),
                                ],
                                &["CWE-416"],
                            );
                        }
                    }
                }
            }
        }
        // Case (b): `const cartPanel = store.cart`
        else if rhs.kind() == "member_expression" {
            if let (Some(obj), Some(prop)) = (
                rhs.child_by_field_name("object"),
                rhs.child_by_field_name("property"),
            ) {
                if obj.kind() == "identifier" {
                    if let Some(owner_key) =
                        binding_key(text(obj, source).trim(), Span::of(obj), resolve)
                    {
                        let prop_name = text(prop, source).trim();
                        let mut inv_spans: Vec<(Span, Span)> = Vec::new();
                        for &c in all {
                            if c.start_byte() <= origin_span.end
                                || !same_function(report, origin_span, Span::of(c))
                            {
                                continue;
                            }
                            if c.kind() == "assignment_expression" {
                                if let Some(alhs) = left(c) {
                                    if alhs.kind() == "member_expression"
                                        && alhs.child_by_field_name("object").is_some_and(|o| {
                                            binding_key(
                                                text(o, source).trim(),
                                                Span::of(o),
                                                resolve,
                                            ) == Some(owner_key)
                                        })
                                        && alhs
                                            .child_by_field_name("property")
                                            .is_some_and(|p| text(p, source).trim() == prop_name)
                                    {
                                        inv_spans.push((Span::of(c), Span::of(c)));
                                    }
                                }
                            } else if c.kind() == "call_expression" {
                                if let Some(fn_node) = callee(c) {
                                    if let Some(entries) =
                                        prop_replacing_helpers.get(text(fn_node, source).trim())
                                    {
                                        if let Some(&(_, _, assign_span)) = entries
                                            .iter()
                                            .find(|(ok, pn, _)| *ok == owner_key && pn == prop_name)
                                        {
                                            inv_spans.push((Span::of(c), assign_span));
                                        }
                                    }
                                }
                            }
                        }
                        if let Some(&(call_or_assign, detail_span)) = inv_spans.first() {
                            let uses: Vec<Span> = all
                                .iter()
                                .filter(|u| {
                                    u.start_byte() > call_or_assign.end
                                        && same_function(report, origin_span, Span::of(**u))
                                        && u.kind() == "member_expression"
                                        && u.child_by_field_name("object").is_some_and(|o| {
                                            o.kind() == "identifier"
                                                && binding_key(
                                                    text(o, source).trim(),
                                                    Span::of(o),
                                                    resolve,
                                                ) == Some(saved_key)
                                        })
                                })
                                .map(|u| Span::of(*u))
                                .collect();
                            if !uses.is_empty() {
                                emit(
                                    report,
                                    uses[0],
                                    MECH_STALE_OWNER_REF,
                                    "Saved reference is used after the owner replaced that property; updates target the retired live object.",
                                    &[origin_span],
                                    &[call_or_assign, detail_span],
                                    &uses,
                                    vec![
                                        "Reassigning an owner property leaves earlier object references alive but detached from the owner's current state.".into(),
                                    ],
                                    &["CWE-416"],
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}

fn analyze_python(
    all: &[Node<'_>],
    source: &str,
    report: &mut DocumentReport,
    resolve: &impl Fn(&str, Span) -> Option<Span>,
) {
    // 1. memoryview across resize (`view = memoryview(buf)` -> `buf.extend(...)` without prior release)
    for &node in all {
        if node.kind() != "assignment" {
            continue;
        }
        let Some(lhs) = left(node) else { continue };
        let Some(rhs) = right(node) else { continue };
        if lhs.kind() != "identifier" || rhs.kind() != "call" {
            continue;
        }
        if callee(rhs).is_none_or(|c| text(c, source).trim() != "memoryview") {
            continue;
        }
        let Some(&buf_arg) = args(rhs).first() else {
            continue;
        };
        let Some(view_key) = binding_key(text(lhs, source).trim(), Span::of(lhs), resolve) else {
            continue;
        };
        let Some(buf_key) = binding_key(base(buf_arg, source), Span::of(buf_arg), resolve) else {
            continue;
        };
        let origin_span = Span::of(rhs);

        // Find resizing calls on `buf_key` after `origin_span.end`
        let resizes: Vec<Span> = all
            .iter()
            .filter(|c| {
                c.kind() == "call"
                    && c.start_byte() > origin_span.end
                    && same_function(report, origin_span, Span::of(**c))
                    && matches!(method(**c, source), "extend" | "append" | "clear" | "pop")
                    && receiver(**c).is_some_and(|r| {
                        binding_key(base(r, source), Span::of(r), resolve) == Some(buf_key)
                    })
            })
            .filter(|c| {
                // Check if `view_key.release()` was called before `c`
                !all.iter().any(|r| {
                    r.kind() == "call"
                        && r.start_byte() > origin_span.end
                        && r.start_byte() < c.start_byte()
                        && same_function(report, origin_span, Span::of(*r))
                        && method(*r, source) == "release"
                        && receiver(*r).is_some_and(|rv| {
                            binding_key(base(rv, source), Span::of(rv), resolve) == Some(view_key)
                        })
                })
            })
            .map(|c| Span::of(*c))
            .collect();

        if let Some(&resize_span) = resizes.first() {
            emit(
                report,
                resize_span,
                MECH_FREED_OR_RELEASED,
                "Resizing a bytearray while a memoryview export is still active raises BufferError.",
                &[origin_span],
                &[resize_span],
                &[resize_span],
                vec![
                    "Active memoryview exports lock the underlying buffer against resizing until released.".into(),
                ],
                &["CWE-416"],
            );
        }
    }

    // 2. Saved memoryview read after `with memoryview(buf) as view:` context exit
    for &node in all {
        if node.kind() != "with_statement" {
            continue;
        }
        let with_span = Span::of(node);
        let with_nodes = nodes(node);
        // Find `as_pattern` with `memoryview(...)`
        let mut mv_alias: Option<(String, Option<BindingKey>, Span)> = None;
        for &wn in &with_nodes {
            if wn.kind() == "as_pattern" {
                let wtxt = text(wn, source);
                if wtxt.contains("memoryview(") {
                    if let Some(target) = wn.child_by_field_name("alias") {
                        let id = target.named_child(0).unwrap_or(target);
                        let mv_name = text(id, source).trim().to_string();
                        if !mv_name.is_empty() {
                            let k = binding_key(&mv_name, Span::of(id), resolve);
                            mv_alias = Some((mv_name, k, Span::of(wn)));
                        }
                    }
                }
            }
        }
        let Some((mv_name, mv_key, mv_origin)) = mv_alias else {
            continue;
        };

        // Find any binding assigned directly to `mv_name` (NOT `mv.tobytes()` / `bytes(mv)`) inside the with block
        let mut escaped_vars: Vec<(String, Option<BindingKey>, Span)> =
            vec![(mv_name.clone(), mv_key, mv_origin)];
        for &wn in &with_nodes {
            if wn.kind() == "assignment" {
                if let (Some(lhs), Some(rhs)) = (left(wn), right(wn)) {
                    if lhs.kind() == "identifier"
                        && rhs.kind() == "identifier"
                        && text(rhs, source).trim() == mv_name
                        && binding_key(&mv_name, Span::of(rhs), resolve) == mv_key
                    {
                        let lname = text(lhs, source).trim().to_string();
                        let ek = binding_key(&lname, Span::of(lhs), resolve);
                        escaped_vars.push((lname, ek, Span::of(wn)));
                    }
                }
            }
        }

        // Look for uses of any escaped memoryview binding strictly AFTER `with_span.end`
        for (ename, ek, escape_span) in escaped_vars {
            let uses: Vec<Span> = all
                .iter()
                .filter(|u| {
                    u.start_byte() >= with_span.end
                        && same_function(report, with_span, Span::of(**u))
                        && (u.kind() == "subscript"
                            && u.child_by_field_name("value").is_some_and(|v| {
                                v.kind() == "identifier"
                                    && text(v, source).trim() == ename
                                    && binding_key(&ename, Span::of(v), resolve) == ek
                            })
                            || u.kind() == "call"
                                && receiver(**u).is_some_and(|r| {
                                    r.kind() == "identifier"
                                        && text(r, source).trim() == ename
                                        && binding_key(&ename, Span::of(r), resolve) == ek
                                }))
                })
                .map(|u| Span::of(*u))
                .collect();
            if !uses.is_empty() {
                emit(
                    report,
                    uses[0],
                    MECH_FREED_OR_RELEASED,
                    "Saved memoryview is accessed after its context manager exited and released the export.",
                    &[mv_origin, escape_span],
                    &[with_span],
                    &uses,
                    vec![
                        "Exiting a memoryview context manager releases the view; snapshot with tobytes() while the view is active.".into(),
                    ],
                    &["CWE-416"],
                );
            }
        }
    }

    // 3. WeakValueDictionary eviction: `cache = weakref.WeakValueDictionary(); cache[k] = row; del row; cache.get(k)`
    let mut weak_caches: HashMap<BindingKey, Span> = HashMap::new();
    for &node in all {
        if node.kind() != "assignment" {
            continue;
        }
        let Some(lhs) = left(node) else { continue };
        let Some(rhs) = right(node) else { continue };
        if lhs.kind() == "identifier"
            && rhs.kind() == "call"
            && method(rhs, source) == "WeakValueDictionary"
        {
            if let Some(ck) = binding_key(text(lhs, source).trim(), Span::of(lhs), resolve) {
                weak_caches.insert(ck, Span::of(rhs));
            }
        }
    }

    for (&cache_key, &cache_origin) in &weak_caches {
        // Find `cache[k] = row`
        for &node in all {
            if node.kind() != "assignment"
                || node.start_byte() <= cache_origin.end
                || !same_function(report, cache_origin, Span::of(node))
            {
                continue;
            }
            let Some(lhs) = left(node) else { continue };
            let Some(rhs) = right(node) else { continue };
            if lhs.kind() != "subscript" || rhs.kind() != "identifier" {
                continue;
            }
            let Some(obj) = lhs.child_by_field_name("value") else {
                continue;
            };
            if binding_key(base(obj, source), Span::of(obj), resolve) != Some(cache_key) {
                continue;
            }
            let Some(row_key) = binding_key(text(rhs, source).trim(), Span::of(rhs), resolve)
            else {
                continue;
            };
            let key_lit = lhs
                .child_by_field_name("subscript")
                .map(|s| strip_quotes(text(s, source)).to_string())
                .unwrap_or_default();

            // Find `del row` after `node.end_byte()`
            let dels: Vec<Span> = all
                .iter()
                .filter(|d| {
                    d.kind() == "delete_statement"
                        && d.start_byte() > node.end_byte()
                        && same_function(report, cache_origin, Span::of(**d))
                        && nodes(**d).iter().any(|id| {
                            id.kind() == "identifier"
                                && binding_key(text(*id, source).trim(), Span::of(*id), resolve)
                                    == Some(row_key)
                        })
                })
                .map(|d| Span::of(*d))
                .collect();
            let Some(&del_span) = dels.first() else {
                continue;
            };

            // Check if another strong reference to `row_key` is retained (e.g. `retained = [row]`) before `del_span`
            let strong_retained = all.iter().any(|a| {
                a.kind() == "assignment"
                    && a.start_byte() > node.start_byte()
                    && a.start_byte() < del_span.start
                    && same_function(report, cache_origin, Span::of(*a))
                    && right(*a).is_some_and(|r| {
                        nodes(r).iter().any(|id| {
                            id.kind() == "identifier"
                                && binding_key(text(*id, source).trim(), Span::of(*id), resolve)
                                    == Some(row_key)
                        })
                    })
            });
            if strong_retained {
                continue;
            }

            // Look for `cache.get(k)` or `cache[k]` after `del_span.end`
            let uses: Vec<Span> = all
                .iter()
                .filter(|u| {
                    u.start_byte() > del_span.end
                        && same_function(report, cache_origin, Span::of(**u))
                        && (u.kind() == "call"
                            && method(**u, source) == "get"
                            && receiver(**u).is_some_and(|r| {
                                binding_key(base(r, source), Span::of(r), resolve)
                                    == Some(cache_key)
                            })
                            && (key_lit.is_empty()
                                || args(**u)
                                    .first()
                                    .is_some_and(|a| strip_quotes(text(*a, source)) == key_lit))
                            || u.kind() == "subscript"
                                && u.child_by_field_name("value").is_some_and(|v| {
                                    binding_key(base(v, source), Span::of(v), resolve)
                                        == Some(cache_key)
                                })
                                && (key_lit.is_empty()
                                    || u.child_by_field_name("subscript")
                                        .is_some_and(|s| strip_quotes(text(s, source)) == key_lit)))
                })
                .map(|u| Span::of(*u))
                .collect();
            if !uses.is_empty() {
                emit(
                    report,
                    uses[0],
                    MECH_MISSING_REFERENT,
                    "WeakValueDictionary entry is read after its only strong reference was deleted; the entry may already be evicted.",
                    &[cache_origin, Span::of(node)],
                    &[del_span],
                    &uses,
                    vec![
                        "WeakValueDictionary does not keep values alive; eviction timing depends on strong reference counts and garbage collection.".into(),
                    ],
                    &["CWE-476"],
                );
            }
        }
    }
}

pub(crate) fn analyze(
    _captures: &[(&str, &str, Node<'_>)],
    root: Node<'_>,
    source: &str,
    report: &mut DocumentReport,
    resolve: impl Fn(&str, Span) -> Option<Span>,
) {
    let all = nodes(root);
    analyze_parameter_rebinding(&all, source, report, &resolve);
    match report.language.as_str() {
        "go" => analyze_go(&all, source, report, &resolve),
        "rust" => analyze_rust(&all, source, report, &resolve),
        "javascript" | "typescript" => analyze_js_ts(&all, source, report, &resolve),
        "python" => analyze_python(&all, source, report, &resolve),
        _ => {}
    }
}
