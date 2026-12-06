from ..snippet_loader import read_snippet

LESSON = {
    "slug": "for-loop-control-flow",
    "cwes": [
        {"id": "CWE-193", "name": "Off-by-one Error", "url": "https://cwe.mitre.org/data/definitions/193.html"},
        {"id": "CWE-834", "name": "Excessive Iteration", "url": "https://cwe.mitre.org/data/definitions/834.html"},
    ],
    "name": "for-Loop Control Flow",
    "tagline": "hand-rolled counters and tangled break / continue",
    "essence": "Manual loop control invites the index and the collection to disagree.",
    "description": "When you drive iteration by hand \u2014 a counter, a captured variable, an in-place edit \u2014 the loop and the data fall out of sync.",
    "examples": [
        {
            "title": "Closure Captures the Loop Variable",
            "intent": "Every closure created in the loop shares one binding, so they all see its final value.",
            "languages": [
                {"name": "JavaScript", "slug": "javascript", "code": read_snippet("mutated-state/for-loop-control-flow/closure-captures-the-loop-variable/example.js"),
                 "explanation": "var is one binding mutated in place; every closure reads its last value. let is fresh per iteration.",
                 "output": "var: [3, 3, 3]\nlet: [0, 1, 2]"},
                {"name": "Python", "slug": "python", "code": read_snippet("mutated-state/for-loop-control-flow/closure-captures-the-loop-variable/example.py"),
                 "explanation": "Python closures capture the variable by reference. A default argument snapshots the value at definition time.",
                 "output": "late-binding: [2, 2, 2]\nsnapshot:    [0, 1, 2]"},
            ],
        },
        {
            "title": "Mutating a Collection While Iterating",
            "intent": "Removing from the very list you are looping over makes the cursor skip elements.",
            "languages": [
                {"name": "Python", "slug": "python", "code": read_snippet("mutated-state/for-loop-control-flow/mutating-a-collection-while-iterating/example.py"),
                 "explanation": "remove() shifts every later element down one, so the loop's index jumps past the next match.",
                 "output": "in-place: [1, 2, 3]   (one 2 survives)\nfilter:   [1, 3]"},
                {"name": "Java", "slug": "java", "code": read_snippet("mutated-state/for-loop-control-flow/mutating-a-collection-while-iterating/example.java"),
                 "explanation": "The for-each iterator fails fast when the collection changes under it. removeIf mutates safely in one pass.",
                 "output": "for-each: ConcurrentModificationException\nremoveIf: blanks removed cleanly"},
            ],
        },
    ],
}
