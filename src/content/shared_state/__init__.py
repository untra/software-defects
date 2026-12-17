from importlib import import_module

LESSON_MODULES = (
    "race_conditions",
    "cross_boundary_state_exposure",
    "resource_contention",
    "stack_overflow",
    "async_io_misuse",
    "pointer_mismanagement",
    "cache_invalidation",
    "threading_mutexes",
    "file_network_access",
    "resource_leaks",
)

FAMILY = {
    "id": "shared-state",
    "cwe_pillar": {"id": "CWE-662", "name": "Improper Synchronization", "url": "https://cwe.mitre.org/data/definitions/662.html"},
    "name": "Bugs of Shared State",
    "short_name": "Shared",
    "category": "shared",
    "tagline": "concurrency and caching of state",
    "color_primary": "DD3333",
    "color_secondary": "F87171",
    "color_deep": "B91C1C",
    "description": "Bugs caused by concurrency, caching, and the distribution of state across multiple independent actors or processes.",
    "essence": "State changes may not be instantaneous, may not be everywhere, and may not be complete.",
    "practice": "Every defect on this page comes from state shared across actors that don't move in lockstep. It shows up as data that's stale, out of order, or 'works on my machine.' The tools that make it easy are threads and mutexes, caches, pass-by-reference, and async code that drops the ball.",
    "symptoms": [
        "Data is inaccessible or out of order",
        "Resources are slow or unavailable",
        "Information is wrong or outdated",
        "Communications are being dropped",
        "\u201cWorks on my machine\u201d",
    ],
    "causes": [
        "race conditions",
        "resource contention",
        "stack overflow bugs",
        "async IO misuse",
        "pointer mismanagement",
        "cache invalidation",
        "threading & mutexes",
        "file or network access",
        "limited hardware resources",
        "resource leaks & shutdown",
    ],
    "tools_hurt": [
        "threading / mutexes",
        "high availability",
        "replication and sharding",
        "operations sloppiness",
        "pass-by-reference",
        "async mismanagement",
    ],
    "philosophies": [
        {"name": "Dining Philosophers", "url": "https://en.wikipedia.org/wiki/Dining_philosophers_problem"},
        {"name": "Fallacies of Distributed Computing", "url": "https://en.wikipedia.org/wiki/Fallacies_of_distributed_computing"},
        {"name": "CAP Theorem", "url": "https://en.wikipedia.org/wiki/CAP_theorem"},
        {"name": "DoD Memory Safety Report", "url": "https://media.defense.gov/2022/Nov/10/2003112742/-1/-1/0/CSI_SOFTWARE_MEMORY_SAFETY.PDF"},
    ],
    "two_hard_note": "cache invalidation",
    # Human <-> Computer analogy table (slide 7)
    "analogy_table": {
        "caption": "Every shared-state problem has a human name. Computers just hit them faster.",
        "rows": [
            {"computer": "Cache Invalidation", "human": "Product Recalls",
             "note": "A product is supplied from a distribution point; changing it means changing every distribution. Invalidation is business logic, a work order that takes a process and happens now."},
            {"computer": "Cross-Boundary State Exposure", "human": "Crossed Phone Lines",
             "note": "On an old party line, one household could lift the receiver and hear another's call. Shared state reused across actors leaks one person's data to the next."},
            {"computer": "Resource Contention", "human": "Tragedy of the Commons",
             "note": "Independent actors each act in their own best interest and deplete a shared resource through uncoordinated allocation."},
            {"computer": "Async Misuse", "human": "Undeliverable Mail",
             "note": "Messages in transit occupy space, and not every message sent over the network gets through. No message may be silently dropped."},
        ],
    },
    # Deadlock vs Livelock (slides 13-15)
    "deadlock_table": {
        "caption": "Two ways concurrency stalls. Both achieve nothing.",
        "rows": [
            {"name": "Deadlock", "human": "an impasse",
             "desc": "Multiple actors wait on one another, each paused until an impossible condition is met. NOTHING IS HAPPENING. NOTHING IS ACHIEVED."},
            {"name": "Livelock", "human": "two people dodging in a hallway",
             "desc": "Actors execute too early and keep reacting to each other; success is impossible unless someone waits. SO MUCH IS HAPPENING. NOTHING IS ACHIEVED."},
        ],
    },
    # Execution model spectrum (project plan + slide 11 memory safety)
    "spectrum": {
        "caption": "How far you are from the metal decides what a shared-state bug costs you.",
        "rows": [
            {"model": "Interpreted", "langs": "Python, JavaScript, Ruby",
             "trait": "Runs inside an interpreter process. Runtime exceptions; the interpreter does its best to recover."},
            {"model": "Compiled (VM)", "langs": "Java, C#",
             "trait": "Bytecode on a sandboxed virtual machine. Exceptions are handled by the VM; recovery is possible."},
            {"model": "Executed (native)", "langs": "C, Rust, Assembly",
             "trait": "Architecture-specific machine code. No exceptions, only segfaults. Memory safety is the whole game."},
        ],
    },
    # Per-defect children. The shared-state family page renders as an overview
    # hub linking to these; each child has its own page, text Lottie, and examples.
    "defects": [import_module(f".{name}", __package__).LESSON for name in LESSON_MODULES],
}
