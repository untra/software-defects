use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub const SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}
impl Span {
    pub fn contains(self, other: Self) -> bool {
        self.start <= other.start && self.end >= other.end
    }
    pub fn is_empty(self) -> bool {
        self.start == self.end
    }
    pub fn len(self) -> usize {
        self.end - self.start
    }
    pub fn of(node: tree_sitter::Node<'_>) -> Self {
        Self {
            start: node.start_byte(),
            end: node.end_byte(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(tag = "kind", content = "parameter", rename_all = "snake_case")]
pub enum Effect {
    LocalMutation,
    ArgumentMutation(usize),
    ReceiverMutation,
    GlobalMutation,
    ExternalRead,
    Nondeterminism,
    StructuralSignal,
    AsyncExecution,
    ResourceAccess,
    Synchronization,
}
impl Effect {
    pub fn observable(&self) -> bool {
        !matches!(self, Self::LocalMutation | Self::StructuralSignal)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Evidence {
    pub uri: String,
    pub range: Span,
    pub rule_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Compound {
    pub class: String,
    pub category: String,
    pub ingredients: [Evidence; 2],
}

#[derive(Debug, Default, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum FindingAssessment {
    #[default]
    Usage,
    Candidate,
    Misuse,
}

#[derive(Debug, Default, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "kebab-case")]
pub enum SignalTier {
    /// Local mutable bindings, local writes, and syntax-only candidates.
    /// Tracked internally for downstream rules; surfaced in LSP when noiseLevel == "all".
    LocalSignal,
    /// Observable mutated / unstructured / shared state actions that make functions
    /// Impure, Unknown/Unstructured, Async, or Shared.
    #[default]
    ObservableState,
    /// Compound defects, blast-radius intersections, and confirmed misuses/warnings.
    CompoundOrConfirmed,
}

#[derive(Debug, Default, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum NoiseLevel {
    Compounds,
    Impure,
    #[default]
    All,
}

impl NoiseLevel {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "compounds" => Some(Self::Compounds),
            "impure" => Some(Self::Impure),
            "all" => Some(Self::All),
            _ => None,
        }
    }

    pub fn includes(self, tier: SignalTier) -> bool {
        match self {
            Self::Compounds => tier >= SignalTier::CompoundOrConfirmed,
            Self::Impure => tier >= SignalTier::ObservableState,
            Self::All => true,
        }
    }
}

#[derive(Debug, Default, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum LensView {
    #[default]
    All,
    CompoundDefects,
    MutatedState,
    UnstructuredState,
    SharedState,
}

impl LensView {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "all" => Some(Self::All),
            "compound-defects" => Some(Self::CompoundDefects),
            "mutated-state" => Some(Self::MutatedState),
            "unstructured-state" => Some(Self::UnstructuredState),
            "shared-state" => Some(Self::SharedState),
            _ => None,
        }
    }

    pub fn includes_family(self, family: &str) -> bool {
        match self {
            Self::All => true,
            Self::CompoundDefects => family == "compound-defects",
            Self::MutatedState => family == "mutated-state",
            Self::UnstructuredState => family == "unstructured-state",
            Self::SharedState => family == "shared-state",
        }
    }

    pub fn includes_category(self, category: StateCategory) -> bool {
        match self {
            Self::All => true,
            Self::CompoundDefects => category == StateCategory::CompoundDefects,
            Self::MutatedState => category == StateCategory::MutatedState,
            Self::UnstructuredState => category == StateCategory::UnstructuredState,
            Self::SharedState => category == StateCategory::SharedState,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Finding {
    #[serde(default)]
    pub tier: SignalTier,
    #[serde(default)]
    pub assessment: FindingAssessment,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shared_state: Option<crate::shared::SharedState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state_trace: Option<crate::state::StateTrace>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub division_risk: Option<DivisionRisk>,
    pub rule_id: String,
    pub family: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compound: Option<Compound>,
    pub defect: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mechanism: Option<String>,
    #[serde(default)]
    pub blast_radius: Vec<Span>,
    pub trigger: Span,
    pub function: Option<Span>,
    pub effect: Effect,
    pub origin: String,
    pub resolution: String,
    pub explanation: String,
    pub evidence: Vec<Evidence>,
    pub call_path: Vec<Evidence>,
    pub related_cwes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Function {
    pub name: String,
    pub range: Span,
    pub body: Span,
    pub parameters: Vec<String>,
    pub effects: Vec<Effect>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Unresolved {
    pub range: Span,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentReport {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state_graph: Option<crate::state::StateGraph>,
    #[serde(default)]
    pub annotations: Vec<StateAnnotation>,
    pub uri: String,
    pub language: String,
    pub source_hash: String,
    pub version: Option<i64>,
    pub functions: Vec<Function>,
    pub findings: Vec<Finding>,
    pub unresolved: Vec<Unresolved>,
    pub parse_errors: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Report {
    pub schema_version: u32,
    pub generation: u64,
    pub documents: Vec<DocumentReport>,
    pub limitations: Vec<String>,
}

pub fn hash(source: &str) -> String {
    format!("{:x}", Sha256::digest(source.as_bytes()))
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct Position {
    pub line: usize,
    pub character: usize,
}

pub struct LineIndex {
    starts: Vec<usize>,
}

impl LineIndex {
    pub fn new(source: &str) -> Self {
        let mut starts = vec![0];
        for (i, b) in source.bytes().enumerate() {
            if b == b'\n' {
                starts.push(i + 1);
            }
        }
        Self { starts }
    }

    pub fn position(&self, source: &str, byte: usize) -> Position {
        let clamped = byte.min(source.len());
        let line = self
            .starts
            .partition_point(|&start| start <= clamped)
            .saturating_sub(1);
        let start = self.starts[line];
        let mut end = clamped;
        while end > start && !source.is_char_boundary(end) {
            end -= 1;
        }
        Position {
            line,
            character: source[start..end].encode_utf16().count(),
        }
    }
}

pub fn position(source: &str, byte: usize) -> Position {
    let clamped = byte.min(source.len());
    let mut end = clamped;
    while end > 0 && !source.is_char_boundary(end) {
        end -= 1;
    }
    let prefix = &source[..end];
    let start = prefix.rfind('\n').map_or(0, |i| i + 1);
    Position {
        line: prefix.bytes().filter(|b| *b == b'\n').count(),
        character: prefix[start..].encode_utf16().count(),
    }
}

pub fn byte_offset(source: &str, pos: Position) -> Option<usize> {
    let mut start = 0;
    for _ in 0..pos.line {
        start += source.get(start..)?.find('\n')? + 1;
    }
    let mut units = 0;
    for (offset, ch) in source[start..].char_indices() {
        if units == pos.character {
            return Some(start + offset);
        }
        if ch == '\n' || ch == '\r' {
            return None;
        }
        units += ch.len_utf16();
        if units > pos.character {
            return None;
        }
    }
    (units == pos.character).then_some(source.len())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DivisionRisk {
    pub confidence: String,
    pub outcome: String,
    pub mutated: bool,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "kebab-case")]
pub enum StateCategory {
    CompoundDefects,
    MutatedState,
    UnstructuredState,
    SharedState,
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "lowercase")]
pub enum AnnotationTarget {
    Function,
    Property,
    Segment,
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AnnotationLabel {
    Impure,
    Mutacious,
    Volatile,
    Polymorphic,
    Untyped,
    Unstable,
    Fragile,
    Corruptible,
    Unstructured,
    Insecure,
    Async,
    Shared,
    Lifecycle,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StateAnnotation {
    pub depth: usize,
    pub category: StateCategory,
    pub target: AnnotationTarget,
    pub range: Span,
    pub position: usize,
    pub label: AnnotationLabel,
    pub function: Option<Span>,
    pub findings: Vec<usize>,
}
