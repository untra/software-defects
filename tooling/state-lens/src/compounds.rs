use crate::model::*;
use std::collections::HashSet;

const RESOLUTION: &str = "potential-overlap";
const FAMILY: &str = "compound-defects";
const P0: &[&str] = &[
    "race-conditions",
    "threading-mutexes",
    "resource-contention",
    "cache-invalidation",
    "pointer-mismanagement",
    "insecure-deserialization",
    "index-out-of-bounds",
    "type-errors",
];

fn span_overlaps(a: Span, b: Span) -> bool {
    a.start < b.end && b.start < a.end
}

fn finding_value_spans(f: &Finding) -> Vec<Span> {
    let mut spans = vec![f.trigger];
    spans.extend(f.blast_radius.iter().copied());
    if let Some(trace) = &f.state_trace {
        spans.extend(trace.origins.iter().map(|l| l.range));
        spans.extend(trace.invalidations.iter().map(|l| l.range));
        spans.extend(trace.affected_uses.iter().map(|l| l.range));
    }
    spans.into_iter().filter(|s| s.start < s.end).collect()
}

fn connected_value_span(a: &Finding, b: &Finding) -> Option<Span> {
    let a_spans = finding_value_spans(a);
    let b_spans = finding_value_spans(b);
    for sa in &a_spans {
        for sb in &b_spans {
            if span_overlaps(*sa, *sb) {
                return Some(Span {
                    start: sa.start.max(sb.start),
                    end: sa.end.min(sb.end),
                });
            }
        }
    }
    None
}

struct NamedRecipe {
    class: &'static str,
    category: &'static str,
    explanation: &'static str,
    cwes: &'static [&'static str],
}

fn pointer_named_recipe(first: &Finding, second: &Finding) -> Option<NamedRecipe> {
    let (ptr, other) = if first.defect == crate::pointer::DEFECT {
        (first, second)
    } else if second.defect == crate::pointer::DEFECT {
        (second, first)
    } else {
        return None;
    };
    match other.defect.as_str() {
        "aliasing-mutable-defaults" => {
            // A stale managed object alone cannot establish a native use-after-free.
            if !crate::pointer::is_freed_or_released(ptr) {
                return None;
            }
            Some(NamedRecipe {
                class: "nondeterminism",
                category: "use-after-free",
                explanation: "Aliased storage is accessed after the underlying storage was freed, detached, or released (use-after-free candidate).",
                cwes: &["CWE-416", "CWE-825"],
            })
        }
        "index-out-of-bounds" => Some(NamedRecipe {
            class: "data-corruption",
            category: "buffer-overflow",
            explanation: "An invalidated or aliased buffer/view is indexed without proven bounds (buffer-overflow candidate).",
            cwes: &["CWE-120", "CWE-787"],
        }),
        "type-errors" => Some(NamedRecipe {
            class: "data-corruption",
            category: "type-confusion-corruption",
            explanation: "A type-coercion or untyped operation intersects with a mismanaged pointer or buffer view on the same value (type-confusion-corruption candidate).",
            cwes: &["CWE-843", "CWE-119"],
        }),
        _ => None,
    }
}

fn compound_class(a: &str, b: &str) -> Option<&'static str> {
    match (a, b) {
        ("mutated-state", "shared-state") | ("shared-state", "mutated-state") => {
            Some("nondeterminism")
        }
        ("shared-state", "unstructured-state") | ("unstructured-state", "shared-state") => {
            Some("data-corruption")
        }
        ("mutated-state", "unstructured-state") | ("unstructured-state", "mutated-state") => {
            Some("runtime-errors")
        }
        _ => None,
    }
}

/// Sweep-line interval overlap synthesis: O(R log R + K) instead of O(F^2 * R^2).
/// Emits `SignalTier::CompoundOrConfirmed` overlaps and promotes participating
/// ingredient findings to `SignalTier::CompoundOrConfirmed`.
pub(crate) fn analyze(report: &mut DocumentReport, deadline: Option<std::time::Instant>) -> bool {
    let mut intervals: Vec<(Span, usize, bool)> = Vec::new();
    for (index, finding) in report.findings.iter().enumerate() {
        if finding.compound.is_some() {
            continue;
        }
        let is_p0 = P0.contains(&finding.defect.as_str());
        let regions = if finding.blast_radius.is_empty() {
            std::slice::from_ref(&finding.trigger)
        } else {
            &finding.blast_radius
        };
        for &span in regions {
            if span.start < span.end {
                intervals.push((span, index, is_p0));
            }
        }
    }
    intervals.sort_by_key(|(span, idx, _)| (span.start, span.end, *idx));

    let mut overlaps = Vec::new();
    let mut seen: HashSet<(&'static str, Span, String, String)> = HashSet::new();
    let mut promoted_ingredients: HashSet<usize> = HashSet::new();
    let mut complete = true;
    let mut active: Vec<(Span, usize, bool)> = Vec::new();

    'sweep: for (span, idx, is_p0) in intervals {
        if deadline.is_some_and(|end| std::time::Instant::now() >= end) {
            complete = false;
            break 'sweep;
        }
        active.retain(|(prev, _, _)| prev.end > span.start);
        for &(other_span, other_idx, other_p0) in &active {
            if other_idx == idx || (!is_p0 && !other_p0) {
                continue;
            }
            let (first_idx, second_idx) = if other_idx < idx {
                (other_idx, idx)
            } else {
                (idx, other_idx)
            };
            let first = &report.findings[first_idx];
            let second = &report.findings[second_idx];
            let Some(class) = compound_class(&first.family, &second.family) else {
                continue;
            };
            let range = Span {
                start: span.start.max(other_span.start),
                end: span.end.min(other_span.end),
            };
            if range.start >= range.end {
                continue;
            }
            let named = pointer_named_recipe(first, second);
            let category = named.as_ref().map_or(RESOLUTION, |r| r.category);
            let defect_name = named.as_ref().map_or(class, |r| r.category);
            let resolution_name = category;
            let explanation = named.as_ref().map_or(
                "Effects from two state families overlap in this region. This is a potential compound-defect area, not evidence that the combined failure occurs.",
                |r| r.explanation,
            );
            let related_cwes: Vec<String> = named
                .as_ref()
                .map(|r| r.cwes.iter().map(|s| (*s).into()).collect())
                .unwrap_or_default();
            if !seen.insert((
                category,
                range,
                first.rule_id.clone(),
                second.rule_id.clone(),
            )) {
                continue;
            }
            promoted_ingredients.insert(first_idx);
            promoted_ingredients.insert(second_idx);
            let ingredients = [first, second].map(|finding| Evidence {
                uri: report.uri.clone(),
                range: finding.trigger,
                rule_id: finding.rule_id.clone(),
            });
            overlaps.push(Finding {
                tier: SignalTier::CompoundOrConfirmed,
                assessment: FindingAssessment::Candidate,
                shared_state: None,
                state_trace: None,
                division_risk: None,
                rule_id: format!("{}.{}.{}.{}", report.language, FAMILY, class, category),
                family: FAMILY.into(),
                defect: defect_name.into(),
                mechanism: Some(category.into()),
                compound: Some(Compound {
                    class: class.into(),
                    category: category.into(),
                    ingredients: ingredients.clone(),
                }),
                blast_radius: vec![range],
                trigger: range,
                function: first.function.filter(|f| Some(*f) == second.function),
                effect: Effect::StructuralSignal,
                origin: if first.origin == "direct" && second.origin == "direct" {
                    "direct"
                } else {
                    "propagated"
                }
                .into(),
                resolution: resolution_name.into(),
                explanation: explanation.into(),
                evidence: ingredients.to_vec(),
                call_path: vec![],
                related_cwes,
            });
        }
        active.push((span, idx, is_p0));
    }

    // Also evaluate pointer-mismanagement named recipes when ingredients connect through
    // shared state_trace origins/invalidations/uses (even when trigger spans do not directly overlap).
    let pointer_indices: Vec<usize> = report
        .findings
        .iter()
        .enumerate()
        .filter(|(_, f)| f.compound.is_none() && f.defect == crate::pointer::DEFECT)
        .map(|(i, _)| i)
        .collect();
    for &pidx in &pointer_indices {
        let ptr = &report.findings[pidx];
        for (oidx, other) in report.findings.iter().enumerate() {
            if oidx == pidx || other.compound.is_some() {
                continue;
            }
            let Some(recipe) = pointer_named_recipe(ptr, other) else {
                continue;
            };
            let Some(_shared_span) = connected_value_span(ptr, other) else {
                continue;
            };
            let (first_idx, second_idx) = if pidx < oidx {
                (pidx, oidx)
            } else {
                (oidx, pidx)
            };
            let first = &report.findings[first_idx];
            let second = &report.findings[second_idx];
            let range = ptr.trigger;
            if range.start >= range.end
                || !seen.insert((
                    recipe.category,
                    range,
                    first.rule_id.clone(),
                    second.rule_id.clone(),
                ))
            {
                continue;
            }
            promoted_ingredients.insert(first_idx);
            promoted_ingredients.insert(second_idx);
            let ingredients = [first, second].map(|finding| Evidence {
                uri: report.uri.clone(),
                range: finding.trigger,
                rule_id: finding.rule_id.clone(),
            });
            overlaps.push(Finding {
                tier: SignalTier::CompoundOrConfirmed,
                assessment: FindingAssessment::Candidate,
                shared_state: None,
                state_trace: None,
                division_risk: None,
                rule_id: format!(
                    "{}.{}.{}.{}",
                    report.language, FAMILY, recipe.class, recipe.category
                ),
                family: FAMILY.into(),
                defect: recipe.category.into(),
                mechanism: Some(recipe.category.into()),
                compound: Some(Compound {
                    class: recipe.class.into(),
                    category: recipe.category.into(),
                    ingredients: ingredients.clone(),
                }),
                blast_radius: vec![range],
                trigger: range,
                function: first.function.filter(|f| Some(*f) == second.function),
                effect: Effect::StructuralSignal,
                origin: if first.origin == "direct" && second.origin == "direct" {
                    "direct"
                } else {
                    "propagated"
                }
                .into(),
                resolution: recipe.category.into(),
                explanation: recipe.explanation.into(),
                evidence: ingredients.to_vec(),
                call_path: vec![],
                related_cwes: recipe.cwes.iter().map(|s| (*s).into()).collect(),
            });
        }
    }

    for idx in promoted_ingredients {
        report.findings[idx].tier = SignalTier::CompoundOrConfirmed;
    }
    report.findings.extend(overlaps);
    complete
}
