use crate::fact_index::FactIndex;
use crate::model::{Effect, Finding, FindingAssessment, SignalTier, StateCategory};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntityTarget {
    Binding,
    Property,
    Expression,
    Function,
    CrossFile,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FactKind {
    Function,
    Binding,
    Write,
    Call,
    AsyncSite,
    Division,
    Loop,
    Return,
    Indexing,
    Branch,
    TypeOp,
    Macro,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FollowUpStage {
    PropagateFunctionEffect,
    StateGraphWitness,
    CompoundIngredient,
}

#[derive(Debug, Clone, Copy)]
pub struct CheckSpec {
    pub id: &'static str,
    pub consumes: &'static [FactKind],
    pub target: EntityTarget,
    pub default_tier: SignalTier,
}

#[derive(Debug, Clone, Copy)]
pub struct RuleSpec {
    pub defect: &'static str,
    pub family: StateCategory,
    pub checks: &'static [CheckSpec],
    pub follow_up: &'static [FollowUpStage],
}

impl RuleSpec {
    /// Phase-1 discovery check: returns true if the document's `FactIndex`
    /// contains any candidate constructs required by this rule's checks.
    /// Only skips rules whose required AST constructs are universally tracked
    /// across all 5 language grammars.
    pub(crate) fn has_candidates(&self, facts: &FactIndex) -> bool {
        match self.defect {
            "for-loop-control-flow" => facts.has_loops,
            "macro-mixin-misuse" => facts.has_calls || facts.has_macros,
            _ => true,
        }
    }
}

use EntityTarget as E;
use FactKind as F;
use FollowUpStage as S;
use SignalTier as T;
use StateCategory as C;

/// Unified registry of all software defect rules, their encompassed checks,
/// entity targets, default signal tiers, and follow-up stages.
pub const RULES: &[RuleSpec] = &[
    RuleSpec {
        defect: crate::recursion::DEFECT,
        family: C::SharedState,
        checks: &[CheckSpec {
            id: crate::recursion::MECHANISM,
            consumes: &[F::Function, F::Call, F::Branch],
            target: E::Function,
            default_tier: T::LocalSignal,
        }],
        follow_up: &[],
    },
    // --- Mutated State ---
    RuleSpec {
        defect: "var-let-mut",
        family: C::MutatedState,
        checks: &[
            CheckSpec {
                id: "local-mutable-binding",
                consumes: &[F::Binding],
                target: E::Binding,
                default_tier: T::LocalSignal,
            },
            CheckSpec {
                id: "outer-or-param-write",
                consumes: &[F::Write],
                target: E::Function,
                default_tier: T::ObservableState,
            },
        ],
        follow_up: &[S::PropagateFunctionEffect, S::StateGraphWitness],
    },
    RuleSpec {
        defect: "impure-functions",
        family: C::MutatedState,
        checks: &[
            CheckSpec {
                id: "external-mutable-read",
                consumes: &[F::Binding, F::Function],
                target: E::Function,
                default_tier: T::ObservableState,
            },
            CheckSpec {
                id: "mutating-method-call",
                consumes: &[F::Call],
                target: E::Function,
                default_tier: T::ObservableState,
            },
            CheckSpec {
                id: "keyed-collection-param-write",
                consumes: &[F::Function, F::Call],
                target: E::Function,
                default_tier: T::ObservableState,
            },
        ],
        follow_up: &[S::PropagateFunctionEffect, S::CompoundIngredient],
    },
    RuleSpec {
        defect: "aliasing-mutable-defaults",
        family: C::MutatedState,
        checks: &[
            CheckSpec {
                id: "syntax-alias-candidate",
                consumes: &[F::Binding, F::Call],
                target: E::Property,
                default_tier: T::LocalSignal,
            },
            CheckSpec {
                id: "object-identity-write-read",
                consumes: &[F::Write, F::Call, F::Binding],
                target: E::Property,
                default_tier: T::ObservableState,
            },
        ],
        follow_up: &[S::StateGraphWitness, S::CompoundIngredient],
    },
    RuleSpec {
        defect: "this-mutation",
        family: C::MutatedState,
        checks: &[
            CheckSpec {
                id: "receiver-write",
                consumes: &[F::Write],
                target: E::Function,
                default_tier: T::ObservableState,
            },
            CheckSpec {
                id: "receiver-signature",
                consumes: &[F::Function],
                target: E::Function,
                default_tier: T::LocalSignal,
            },
        ],
        follow_up: &[S::PropagateFunctionEffect],
    },
    RuleSpec {
        defect: "increment-decrement-operators",
        family: C::MutatedState,
        checks: &[CheckSpec {
            id: "update-or-bitwise-op",
            consumes: &[F::Write, F::Division],
            target: E::Expression,
            default_tier: T::LocalSignal,
        }],
        follow_up: &[S::StateGraphWitness],
    },
    RuleSpec {
        defect: "for-loop-control-flow",
        family: C::MutatedState,
        checks: &[CheckSpec {
            id: "loop-with-state-write",
            consumes: &[F::Loop, F::Write],
            target: E::Expression,
            default_tier: T::LocalSignal,
        }],
        follow_up: &[],
    },
    RuleSpec {
        defect: "improper-initialization",
        family: C::MutatedState,
        checks: &[CheckSpec {
            id: "default-or-uninitialized-field",
            consumes: &[F::Binding, F::Division],
            target: E::Property,
            default_tier: T::LocalSignal,
        }],
        follow_up: &[],
    },
    RuleSpec {
        defect: "macro-mixin-misuse",
        family: C::MutatedState,
        checks: &[CheckSpec {
            id: "object-assign-or-macro",
            consumes: &[F::Call, F::Macro],
            target: E::Expression,
            default_tier: T::LocalSignal,
        }],
        follow_up: &[],
    },
    RuleSpec {
        defect: "time-money-entropy",
        family: C::MutatedState,
        checks: &[CheckSpec {
            id: "clock-or-entropy-api",
            consumes: &[F::Call],
            target: E::Function,
            default_tier: T::ObservableState,
        }],
        follow_up: &[S::PropagateFunctionEffect, S::CompoundIngredient],
    },
    RuleSpec {
        defect: "volatile-properties",
        family: C::MutatedState,
        checks: &[CheckSpec {
            id: "cross-module-property-mutation",
            consumes: &[F::Write, F::Call],
            target: E::CrossFile,
            default_tier: T::ObservableState,
        }],
        follow_up: &[S::CompoundIngredient],
    },
    // --- Shared State ---
    RuleSpec {
        defect: "async-io-misuse",
        family: C::SharedState,
        checks: &[CheckSpec {
            id: "async-task-or-suspension",
            consumes: &[F::AsyncSite, F::Call],
            target: E::Function,
            default_tier: T::ObservableState,
        }],
        follow_up: &[S::PropagateFunctionEffect, S::CompoundIngredient],
    },
    RuleSpec {
        defect: "race-conditions",
        family: C::SharedState,
        checks: &[CheckSpec {
            id: "concurrent-shared-write",
            consumes: &[F::Write, F::Call, F::AsyncSite],
            target: E::Function,
            default_tier: T::ObservableState,
        }],
        follow_up: &[S::PropagateFunctionEffect, S::CompoundIngredient],
    },
    RuleSpec {
        defect: "threading-mutexes",
        family: C::SharedState,
        checks: &[CheckSpec {
            id: "lock-lifecycle-and-misuse",
            consumes: &[F::Call],
            target: E::Function,
            default_tier: T::ObservableState,
        }],
        follow_up: &[S::PropagateFunctionEffect, S::CompoundIngredient],
    },
    RuleSpec {
        defect: "file-network-access",
        family: C::SharedState,
        checks: &[CheckSpec {
            id: "io-boundary-access",
            consumes: &[F::Call],
            target: E::Function,
            default_tier: T::ObservableState,
        }],
        follow_up: &[S::PropagateFunctionEffect, S::CompoundIngredient],
    },
    RuleSpec {
        defect: "resource-contention",
        family: C::SharedState,
        checks: &[CheckSpec {
            id: "shared-resource-contention",
            consumes: &[F::Call, F::AsyncSite, F::Branch],
            target: E::Function,
            default_tier: T::ObservableState,
        }],
        follow_up: &[S::PropagateFunctionEffect, S::CompoundIngredient],
    },
    RuleSpec {
        defect: "cache-invalidation",
        family: C::SharedState,
        checks: &[CheckSpec {
            id: "cache-write-invalidation",
            consumes: &[F::Call],
            target: E::Function,
            default_tier: T::ObservableState,
        }],
        follow_up: &[S::PropagateFunctionEffect, S::CompoundIngredient],
    },
    RuleSpec {
        defect: "cross-boundary-state-exposure",
        family: C::SharedState,
        checks: &[CheckSpec {
            id: "cross-boundary-shared-state",
            consumes: &[F::Binding, F::Write],
            target: E::CrossFile,
            default_tier: T::ObservableState,
        }],
        follow_up: &[S::CompoundIngredient],
    },
    RuleSpec {
        defect: crate::resource_leaks::DEFECT,
        family: C::SharedState,
        checks: &[
            CheckSpec {
                id: "resource-lifecycle",
                consumes: &[F::Call],
                target: E::Function,
                default_tier: T::ObservableState,
            },
            CheckSpec {
                id: crate::resource_leaks::UNREMOVED_LISTENER,
                consumes: &[F::Function, F::Call, F::Return],
                target: E::Function,
                default_tier: T::ObservableState,
            },
            CheckSpec {
                id: crate::resource_leaks::UNCLEARED_TIMER,
                consumes: &[F::Function, F::Call],
                target: E::Function,
                default_tier: T::ObservableState,
            },
            CheckSpec {
                id: crate::resource_leaks::UNCLOSED_HANDLE_ON_ERROR,
                consumes: &[F::Function, F::Call, F::Branch, F::Return],
                target: E::Function,
                default_tier: T::ObservableState,
            },
            CheckSpec {
                id: crate::resource_leaks::DEFERRED_CLOSE_IN_LOOP,
                consumes: &[F::Function, F::Call, F::Loop],
                target: E::Function,
                default_tier: T::ObservableState,
            },
            CheckSpec {
                id: crate::resource_leaks::FORGOTTEN_DROP_GUARD,
                consumes: &[F::Function, F::Call],
                target: E::Function,
                default_tier: T::ObservableState,
            },
            CheckSpec {
                id: crate::resource_leaks::RC_REFERENCE_CYCLE,
                consumes: &[F::Function, F::Call, F::Write],
                target: E::Function,
                default_tier: T::ObservableState,
            },
        ],
        follow_up: &[S::CompoundIngredient],
    },
    RuleSpec {
        defect: "pointer-mismanagement",
        family: C::SharedState,
        checks: &[CheckSpec {
            id: "pointer-lifetime-relationship",
            consumes: &[F::Binding, F::Write, F::Call, F::Indexing],
            target: E::Expression,
            default_tier: T::ObservableState,
        }],
        follow_up: &[S::CompoundIngredient],
    },
    // --- Unstructured State ---
    RuleSpec {
        defect: "divide-by-zero",
        family: C::UnstructuredState,
        checks: &[CheckSpec {
            id: "unguarded-division-denominator",
            consumes: &[F::Division],
            target: E::Expression,
            default_tier: T::ObservableState,
        }],
        follow_up: &[S::StateGraphWitness, S::CompoundIngredient],
    },
    RuleSpec {
        defect: "lack-of-input-validation",
        family: C::UnstructuredState,
        checks: &[CheckSpec {
            id: "external-or-unvalidated-input",
            consumes: &[F::Function, F::Call],
            target: E::Property,
            default_tier: T::ObservableState,
        }],
        follow_up: &[S::PropagateFunctionEffect, S::CompoundIngredient],
    },
    RuleSpec {
        defect: "duck-typing-without-contracts",
        family: C::UnstructuredState,
        checks: &[CheckSpec {
            id: "unvalidated-member-or-type-dispatch",
            consumes: &[F::Call, F::Branch, F::TypeOp],
            target: E::Function,
            default_tier: T::ObservableState,
        }],
        follow_up: &[S::CompoundIngredient],
    },
    RuleSpec {
        defect: "index-out-of-bounds",
        family: C::UnstructuredState,
        checks: &[CheckSpec {
            id: "unguarded-subscript-index",
            consumes: &[F::Indexing],
            target: E::Expression,
            default_tier: T::ObservableState,
        }],
        follow_up: &[S::PropagateFunctionEffect, S::CompoundIngredient],
    },
    RuleSpec {
        defect: "insecure-deserialization",
        family: C::UnstructuredState,
        checks: &[CheckSpec {
            id: "unstructured-decode-to-sink",
            consumes: &[F::Call, F::Write],
            target: E::Function,
            default_tier: T::ObservableState,
        }],
        follow_up: &[S::PropagateFunctionEffect, S::CompoundIngredient],
    },
    RuleSpec {
        defect: "missing-undefined-returns",
        family: C::UnstructuredState,
        checks: &[CheckSpec {
            id: "inconsistent-or-missing-return",
            consumes: &[F::Function, F::Return],
            target: E::Function,
            default_tier: T::ObservableState,
        }],
        follow_up: &[S::StateGraphWitness, S::CompoundIngredient],
    },
    RuleSpec {
        defect: "type-errors",
        family: C::UnstructuredState,
        checks: &[CheckSpec {
            id: "coercion-or-untyped-operation",
            consumes: &[F::Division, F::Branch, F::Call, F::TypeOp],
            target: E::Expression,
            default_tier: T::ObservableState,
        }],
        follow_up: &[S::PropagateFunctionEffect, S::CompoundIngredient],
    },
    RuleSpec {
        defect: "unconstrained-inputs",
        family: C::UnstructuredState,
        checks: &[CheckSpec {
            id: "unbounded-allocation-or-loop",
            consumes: &[F::Function, F::Call, F::Loop],
            target: E::Expression,
            default_tier: T::ObservableState,
        }],
        follow_up: &[S::CompoundIngredient],
    },
];

pub fn rule_spec(defect: &str) -> Option<&'static RuleSpec> {
    RULES.iter().find(|r| r.defect == defect)
}

/// Phase-2 classification: determines the `SignalTier` of a verified `Finding`.
/// Local-only bindings/writes and syntax-only candidates are `LocalSignal`
/// (still tracked internally and viewable when `noiseLevel == "all"`).
/// Observable state actions that cause impure/unknown/async/shared functions
/// are `ObservableState`. Compound defects, blast-radius intersections, and
/// confirmed misuses/warnings are `CompoundOrConfirmed`.
pub(crate) fn classify_tier(finding: &Finding) -> SignalTier {
    if finding.compound.is_some() || finding.family == "compound-defects" {
        return SignalTier::CompoundOrConfirmed;
    }
    if finding.assessment == FindingAssessment::Misuse {
        return SignalTier::CompoundOrConfirmed;
    }
    if finding
        .shared_state
        .as_ref()
        .and_then(|s| s.synchronization.as_ref())
        .is_some_and(|s| s.assessment == crate::mutex::Assessment::Misuse)
    {
        return SignalTier::CompoundOrConfirmed;
    }
    if finding
        .division_risk
        .as_ref()
        .is_some_and(|r| r.confidence != "candidate")
    {
        return SignalTier::CompoundOrConfirmed;
    }
    if finding.resolution == crate::aliasing::RESOLUTION
        && finding.state_trace.as_ref().is_some_and(|t| {
            t.requirement.is_some()
                && t.evidence_level == crate::state::EvidenceLevel::FeasibleUnderModel
        })
    {
        return SignalTier::CompoundOrConfirmed;
    }
    if finding.defect == "missing-undefined-returns"
        && finding.state_trace.as_ref().is_some_and(|t| {
            t.evidence_level == crate::state::EvidenceLevel::FeasibleUnderModel
                && t.requirement
                    .as_ref()
                    .is_some_and(|r| r.kind == "producer-result")
        })
    {
        return SignalTier::CompoundOrConfirmed;
    }
    if finding.effect.observable() {
        return SignalTier::ObservableState;
    }
    if finding.shared_state.is_some()
        || finding.resolution == crate::aliasing::RESOLUTION
        || finding.resolution == crate::pointer::RESOLUTION
        || matches!(
            finding.resolution.as_str(),
            "async-function"
                | "async-execution"
                | "external-input"
                | "external-input-binding"
                | "unsafe-input-execution"
                | "runtime-type-dispatch"
                | "resource-lifecycle"
                | "resource-binding"
        )
    {
        return SignalTier::ObservableState;
    }
    if finding.resolution == crate::unstructured::RESOLUTION {
        return if matches!(
            finding.mechanism.as_deref(),
            Some("boundary-input" | "boundary-output")
        ) && finding.assessment == FindingAssessment::Usage
        {
            SignalTier::LocalSignal
        } else {
            SignalTier::ObservableState
        };
    }
    if matches!(
        finding.effect,
        Effect::LocalMutation | Effect::StructuralSignal
    ) && matches!(
        finding.resolution.as_str(),
        "syntax" | "candidate" | "binding-analysis"
    ) {
        return SignalTier::LocalSignal;
    }
    rule_spec(&finding.defect)
        .and_then(|spec| spec.checks.first())
        .map_or(SignalTier::ObservableState, |c| c.default_tier)
}
