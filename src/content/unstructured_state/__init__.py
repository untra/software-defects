from importlib import import_module

LESSON_MODULES = (
    "divide_by_zero",
    "type_errors",
    "index_out_of_bounds",
    "lack_of_input_validation",
    "unconstrained_inputs",
    "duck_typing_without_contracts",
    "missing_undefined_returns",
    "version_library_mismanagement",
    "insecure_deserialization",
)

FAMILY = {
    "id": "unstructured-state",
    "cwe_pillar": {"id": "CWE-707", "name": "Improper Neutralization", "url": "https://cwe.mitre.org/data/definitions/707.html"},
    "name": "Bugs of Unstructured State",
    "short_name": "Unstructured",
    "category": "unstructured",
    "tagline": "consuming unknown input as state",
    "color_primary": "3D85C6",
    "color_secondary": "6FA8DC",
    "color_deep": "0B5394",
    "description": "Bugs caused by consuming unknown or inadequately validated input as state, without type checking or structural contracts.",
    "essence": "Data without shape, type, or contract; the mismatch cascades downstream.",
    "practice": "Each defect here starts the same way: input consumed as state with no shape or contract to hold it. It shows up as data that doesn't fit its container and bugs that linger no matter how many tests you add. The tools that make it easy are dynamic types, missing validation, and eval/parse that trust whatever they're handed.",
    "symptoms": [
        "Information doesn't fit its expected container",
        "Latent, lingering bugs even with more tests",
        "Poor big-O performance with respect to input size",
        "The problem moves around or persists",
    ],
    "causes": [
        "divide by zero",
        "type errors",
        "index out of bounds",
        "lack of input validation",
        "unconstrained inputs",
        "goto statements",
        "duck typing without contracts",
        "missing / undefined returns",
        "version & library mismanagement",
        "insecure deserialization",
    ],
    "tools_hurt": [
        "dynamic & duck types",
        "lack of validation",
        "garbage in, garbage out",
        "Any typing",
        "nullability without handling",
        "mixed types in collections",
        "unbounded shapes & sizes",
        "eval() or parse()",
    ],
    "philosophies": [
        {"name": "The Art of Data Contract Design", "url": "https://martinfowler.com/articles/consumerDrivenContracts.html"},
        {"name": "Railway Oriented Programming", "url": "https://fsharpforfunandprofit.com/rop/"},
        {"name": "Refactoring Guru: State", "url": "https://refactoring.guru/design-patterns/state"},
        {"name": "Parse, don't validate", "url": "https://lexi-lambda.github.io/blog/2019/11/05/parse-don-t-validate/"},
    ],
    "two_hard_note": None,
    # The original unstructured state: control flow you cannot follow. goto is
    # no longer a defect of its own here, but it earns a place in the narrative.
    "pullquote": {
        "tag": "control flow",
        "heading": "goto was the original unstructured state",
        "text": "The go to statement as it stands is just too primitive; it is too much an invitation to make a mess of one's program. The quality of programmers is a decreasing function of the density of go to statements in the code they produce.",
        "attribution": "Edsger W. Dijkstra, “Go To Statement Considered Harmful” (1968)",
    },
    # Input Validation Rules of Thumb (slides 33-35)
    "rules": {
        "title": "Input Validation Rules of Thumb",
        "groups": [
            {"verb": "Reading", "expect": "Read values are correct, up-to-date, and trustworthy \u2014 until you have validated their structure and type, assume none of that is true."},
            {"verb": "Writing", "expect": "Written values are structured correctly, atomic, consistent, idempotent, and durable. Falsey and NULL values are handled safely, not by accident."},
            {"verb": "Executing", "expect": "An executed value is code, and code for the correct interpreter \u2014 and it can be interpreted correctly. (Wait, why are we executing input again?)"},
        ],
    },
    # Knight Capital case study (slide 32)
    "case_study": {
        "title": "Knight Capital Group",
        "meta": "August 1, 2012 \u00b7 45 minutes \u00b7 $440 million",
        "body": "A new deployment landed on old hardware still configured to run repurposed, retired code. A technician had missed one node in the cluster when installing the new trading software. For 45 minutes the cluster sent the firm millions of unintended orders before anyone could pull the deployment.",
        "points": [
            "System miscommunication snowballed into destruction",
            "Reused data structures meant a dead flag now triggered live trades",
            "No input validation on the orders being fired",
            "No architectural discipline to stop a partial deploy",
        ],
        "kicker": "Fintech at scale means no backsies.",
        "link": "https://en.wikipedia.org/wiki/Knight_Capital_Group#2012_stock_trading_disruption",
    },
    # Per-defect children. The unstructured-state family page renders as an
    # overview hub linking to these; each child has its own page, blue text
    # Lottie, and worked examples. Slugs match the animation filenames.
    "defects": [import_module(f".{name}", __package__).LESSON for name in LESSON_MODULES],
}
