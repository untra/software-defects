use crate::model::*;
use std::collections::HashSet;

const RESOLUTION: &str = "potential-overlap";
const FAMILY: &str = "compound-defects";
const P0: &[&str] = &[
    "race-conditions",
    "threading-mutexes",
    "resource-contention",
    "cache-invalidation",
    "insecure-deserialization",
    "index-out-of-bounds",
    "type-errors",
];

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
            if range.start >= range.end
                || !seen.insert((
                    class,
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
                rule_id: format!("{}.{}.{}.{}", report.language, FAMILY, class, RESOLUTION),
                family: FAMILY.into(),
                defect: class.into(),
                mechanism: Some(RESOLUTION.into()),
                compound: Some(Compound {
                    class: class.into(),
                    category: RESOLUTION.into(),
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
                resolution: RESOLUTION.into(),
                explanation: "Effects from two state families overlap in this region. This is a potential compound-defect area, not evidence that the combined failure occurs.".into(),
                evidence: ingredients.to_vec(),
                call_path: vec![],
                related_cwes: vec![],
            });
        }
        active.push((span, idx, is_p0));
    }

    for idx in promoted_ingredients {
        report.findings[idx].tier = SignalTier::CompoundOrConfirmed;
    }
    report.findings.extend(overlaps);
    complete
}
