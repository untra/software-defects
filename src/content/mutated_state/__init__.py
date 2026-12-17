from importlib import import_module

LESSON_MODULES = (
    "var_let_mut",
    "aliasing_mutable_defaults",
    "for_loop_control_flow",
    "this_mutation",
    "time_money_entropy",
    "impure_functions",
    "macro_mixin_misuse",
    "volatile_properties",
    "increment_decrement_operators",
    "improper_initialization",
)

FAMILY = {
    "id": "mutated-state",
    "cwe_pillar": {"id": "CWE-664", "name": "Improper Control of a Resource Through its Lifetime", "url": "https://cwe.mitre.org/data/definitions/664.html"},
    "name": "Bugs of Mutated State",
    "short_name": "Mutated",
    "category": "mutated",
    "tagline": "changing the state of a program",
    "color_primary": "78A65A",
    "color_secondary": "93C47D",
    "color_deep": "4F7942",
    "description": "Bugs caused by changing the state of a program in ways that create unpredictability, where information and control flow become untraced.",
    "essence": "Results diverge from expectations when state changes go untracked.",
    "practice": "These nine defects share one root: state that changes where nobody is watching. It shows up downstream — wrong results, flaky tests, output that won't reproduce — long after the mutation that caused it. The tools that make it easy are the everyday ones: a reassignable binding, a hand-rolled loop counter, a method that quietly rewrites its object.",
    "symptoms": [
        "Wrong or unexpected results",
        "Unpredictable function output or operation",
        "Edge cases abounding in code",
        "Test flakiness and complexity",
    ],
    "causes": [
        "var / let / mut declarations",
        "off-by-one errors",
        "for-loop control flow",
        "this mutation",
        "time / money / entropy",
        "impure functions",
        "macro / mixin misuse",
        "++ / -- & integer overflow",
        "improper initialization",
    ],
    "tools_hurt": [
        "let / var / mut",
        "for loops and control flow",
        "classes and this misuse",
        "uninitialized state / defaults",
        "Math.random() & Date.now()",
        "macros & mixin misuse",
        "++ / -- & overflow",
        "binary operators",
    ],
    "philosophies": [
        {"name": "Reactive Manifesto", "url": "https://www.reactivemanifesto.org"},
        {"name": "Why Functional Programming Matters", "url": "https://www.cs.kent.ac.uk/people/staff/dat/miranda/whyfp90.pdf"},
        {"name": "Tidy Tools Manifesto", "url": "https://tidyverse.tidyverse.org/articles/manifesto.html"},
        {"name": "Refactoring Guru: State", "url": "https://refactoring.guru/design-patterns/state"},
    ],
    "pullquote": {
        "text": "Through gradual practice and research, write entirely pure functions in typed languages on sandboxed VMs in a Faraday cage \u2014 only then can you never make a mistake when writing software.",
        "attribution": "the unreachable ideal (said with a wink)",
    },
    "two_hard_note": None,
    # Per-defect children. The mutated-state family page renders as an overview
    # hub linking to these; each child has its own page, text Lottie, and examples.
    "defects": [import_module(f".{name}", __package__).LESSON for name in LESSON_MODULES],
}
