from ..snippet_loader import read_snippet

LESSON = {'slug': 'volatile-properties',
 'cwes': [{'id': 'CWE-129',
           'name': 'Improper Validation of Array Index',
           'url': 'https://cwe.mitre.org/data/definitions/129.html',
           'applies_when': 'An index passes a bounds check, the same collection can then '
                           'shrink enough to invalidate it, and the index is used without a '
                           'fresh check.'},
          {'id': 'CWE-642',
           'name': 'External Control of Critical State Data',
           'url': 'https://cwe.mitre.org/data/definitions/642.html',
           'applies_when': 'A caller without authorization can modify a collection, such as a '
                           'role list, that the application trusts when deciding access.'}],
 'name': 'Volatile Properties',
 'tagline': 'collection calls that change the source',
 'essence': "When a caller relies on a collection's state, preserve that state for as long as "
            'the assumption is used, or revalidate the assumption before acting on it.',
 'description': 'A caller relies on a collection staying as it was: its order, its length, or '
                'who may change it. In-place operations such as sort, pop, splice, push and copy '
                'change existing storage, so a helper can break that assumption through a shared '
                'reference. A function that promises a result can reorder the list it was given; '
                'an index checked against a list can outlive a helper that shortens it; a role '
                'list that decides access can be extended by any caller. A mutating call alone is '
                'only a review candidate. It becomes a defect when the code shows which assumption '
                'failed and why. Copy before transforming when the source must remain unchanged; '
                'shallow copies do not isolate nested objects. The runnable pairs below catalog '
                'which operations mutate in each language.',
 'language_review': 'Rust lets a callee change the caller\'s collection only through &mut, which '
                    'the call site must write, so a hidden reorder cannot happen; a checked index '
                    'can still go stale and panic. Go passes slice headers by value: a helper can '
                    'reorder or overwrite the shared backing array, but cannot shorten the '
                    'caller\'s slice unless it takes *[]T. TypeScript readonly arrays reject '
                    'in-place methods at compile time, but only where the type says readonly. '
                    'JavaScript and Python give no guarantee: any reference can sort, pop or append.',
 'rule_design': 'Project analysis. A finding must identify what can change, who can change it, '
                'and which caller guarantee or later operation depends on it. Summarize each '
                'function by the in-place operations it performs on its parameters (reorder, '
                'shrink, grow, overwrite), following resolved calls. Report a call when the callee '
                'returns a result, mutates the argument, and the caller reads that argument again. '
                'Report an index when a bounds check precedes a shrinking operation on the same '
                'collection and the index is used without a fresh check. Sorting preserves length, '
                'so it can violate an ordering guarantee while leaving a bounds check valid. Report '
                'a write when a public function adds a caller-supplied value to a shared '
                'collection that decides access, with no authorization check first. Classify an '
                'unexpected mutation as Volatile Properties alone; add CWE-129 for a stale index; '
                'add CWE-642 when an unauthorized caller can change trusted access state.',
 'examples': [{'title': 'Preserve the source collection',
               'intent': 'Compute a transformed collection while preserving the original. The '
                         'runnable pairs below cover every listed operation and retain relevant '
                         'return values.',
               'languages': [{'name': 'TypeScript',
                              'slug': 'typescript',
                              'code': read_snippet("mutated-state/volatile-properties/preserve-the-source-collection/example.ts"),
                              'explanation': 'toSorted returns a new array. For '
                                             'push/pop/shift/unshift/splice/fill/copyWithin, '
                                             'copying before the operation preserves its return '
                                             'semantics. reverse also has toReversed.',
                              'output': 'source: [3, 1, 2]; sorted: [1, 2, 3]'},
                             {'name': 'Python',
                              'slug': 'python',
                              'code': read_snippet("mutated-state/volatile-properties/preserve-the-source-collection/example.py"),
                              'explanation': 'sorted returns a list. Copy before '
                                             'append/extend/insert/remove/pop/clear or slice '
                                             'assignment; slicing can replace reverse. Preserve '
                                             'exceptions and removal results.',
                              'output': 'source: [3, 1, 2]; ordered: [1, 2, 3]'},
                             {'name': 'Rust',
                              'slug': 'rust',
                              'code': read_snippet("mutated-state/volatile-properties/preserve-the-source-collection/example.rs"),
                              'explanation': 'Clone scalar elements before '
                                             'push/pop/insert/remove/swap_remove/retain/sort/sort_by/reverse/truncate/clear/dedup. '
                                             'Exclusive borrowing prevents concurrent aliases, not '
                                             'unintended changes to caller data.',
                              'output': 'source: [3, 1, 2]; ordered: [1, 2, 3]'},
                             {'name': 'Go',
                              'slug': 'go',
                              'code': read_snippet("mutated-state/volatile-properties/preserve-the-source-collection/example.go"),
                              'explanation': 'Import slices. Clone storage before indexed writes, '
                                             'copy or append. append can overwrite shared backing '
                                             'storage when capacity permits; allocation changes '
                                             'that behavior.',
                              'output': 'source: [3 1 2]; work: [9 1 2]'}]}]}
