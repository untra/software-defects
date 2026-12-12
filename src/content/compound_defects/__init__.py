from importlib import import_module

LESSON_MODULES = (
    "nondeterminism",
    "runtime_errors",
    "data_corruption",
)

FAMILY = {
    "id": "compound-defects",
    # Not a CWE pillar but a CWE *view*: defects made of other defects.
    "cwe_pillar": {"id": "CWE-678", "name": "Composites", "url": "https://cwe.mitre.org/data/definitions/678.html"},
    "name": "Compound Defects",
    "short_name": "Compound",
    "category": "compound",
    "tagline": "defects that emerge from other defects",
    "color_primary": "C9A227",
    "color_secondary": "E6CF6A",
    "color_deep": "8A6D1B",
    "description": "Bugs with no single line number: they emerge where two stateful defects meet. You can only name them by their symptom, because the cause lives in the interaction.",
    "essence": "Two correct-looking defects combine into one that classifies by symptom, not by root cause.",
    "practice": "These three defects are not roots but symptoms. Each is the intersection of two of the stateful families — mutated, shared, and unstructured — and you recognize it by how it feels: an answer that won't reproduce, a crash that only happens live, data that's quietly, permanently wrong. MITRE calls combinations like these Compound weaknesses: Chains (one defect creates the conditions for the next) and Composites (several must occur at once). Fix one ingredient and the smell often persists, because the other half is still there.",
    "symptoms": [
        "The bug cannot be reproduced consistently",
        "Whack-a-mole fixes that won't stay fixed",
        "Crashes first seen live, in the demo",
        "Permanent damage or information exposure",
    ],
    "causes": [
        "mutated × shared state (nondeterminism)",
        "mutated × unstructured state (runtime errors)",
        "shared × unstructured state (data corruption)",
        "an entropy source meeting an observation gap",
        "unvalidated input mutated into illegal state",
        "bad data crossing a shared boundary",
    ],
    "tools_hurt": [
        "concurrency over mutable state",
        "caches over hidden inputs",
        "external input without a contract",
        "rolling deploys / mixed versions",
        "shared memory & deserialization",
        "trust across a boundary",
    ],
    "philosophies": [
        {"name": "MITRE: Chains and Composites", "url": "https://cwe.mitre.org/data/reports/chains_and_composites.html"},
        {"name": "Heisenbug", "url": "https://en.wikipedia.org/wiki/Heisenbug"},
        {"name": "Fallacies of Distributed Computing", "url": "https://en.wikipedia.org/wiki/Fallacies_of_distributed_computing"},
        {"name": "Parse, don't validate", "url": "https://lexi-lambda.github.io/blog/2019/11/05/parse-don-t-validate/"},
    ],
    "pullquote": {
        "text": "A compound defect has no home. Point at the race and the fix is in the cache; point at the cache and the fix is in the clock. The bug lives in the space between two files that each look correct.",
        "attribution": "on debugging the unreproducible",
    },
    "two_hard_note": None,
    "defects": [import_module(f".{name}", __package__).LESSON for name in LESSON_MODULES],
}
