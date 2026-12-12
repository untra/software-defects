use state_lens::{analysis::Engine, model::Finding};

fn findings(engine: &mut Engine) -> Vec<Finding> {
    engine
        .analyze()
        .documents
        .into_iter()
        .flat_map(|d| d.findings)
        .filter(|f| f.defect == "stack-overflow")
        .collect()
}

fn analyze(lang: &str, source: &str) -> Vec<Finding> {
    let mut e = Engine::new().unwrap();
    e.set("file:///fixture".into(), lang, source.into(), Some(1))
        .unwrap();
    findings(&mut e)
}

#[test]
fn cycle_witness_tracks_edits() {
    let mut e = Engine::new().unwrap();
    let first = "file:///project/first.js";
    let second = "file:///project/second.js";
    let source = "import {next} from './second.js'; export function first(){ next(); }";
    let cyclic="import {first} from './first.js'; export function next(){ last(); } function last(){ first(); }";
    e.set(first.into(), "javascript", source.into(), Some(1))
        .unwrap();
    e.set(second.into(), "javascript", cyclic.into(), Some(1))
        .unwrap();
    let f = findings(&mut e);
    assert_eq!(f.len(), 1);
    let path: Vec<_> = f[0]
        .call_path
        .iter()
        .map(|step| {
            let src = if step.uri == first { source } else { cyclic };
            &src[step.range.start..step.range.end]
        })
        .collect();
    assert_eq!(path, ["next()", "last()", "first()"]);
    assert_eq!(f[0].call_path.last().unwrap().range, f[0].trigger);
    e.set(
        second.into(),
        "javascript",
        "export function next(){}".into(),
        Some(2),
    )
    .unwrap();
    assert!(findings(&mut e).is_empty());
    e.set(second.into(), "javascript", cyclic.into(), Some(3))
        .unwrap();
    assert_eq!(findings(&mut e).len(), 1);
    e.remove(second);
    assert!(findings(&mut e).is_empty());
}

#[test]
fn memo_must_survive_descent() {
    let fixed=include_str!("../../../examples-fixed/shared-state/stack-overflow/javascript/01_cyclic_object_deep_clone.js");
    for broken in [
        fixed
            .replace("seen.set(value, copy);", "")
            .replace("return copy;", "seen.set(value, copy); return copy;"),
        fixed.replace("deepClone(v, seen)", "deepClone(v, new Map())"),
        fixed.replace("seen.has(value)", "seen.has({})"),
    ] {
        let f = analyze("javascript", &broken);
        assert_eq!(f.len(), 1);
        assert!(f[0].explanation.contains("revisit"));
    }
}

#[test]
fn synchronous_callbacks() {
    let events = include_str!(
        "../../../examples/shared-state/stack-overflow/javascript/03_mutually_recursive_events.js"
    );
    assert_eq!(analyze("javascript", events)[0].call_path.len(), 2);
    let fixed=include_str!("../../../examples-fixed/shared-state/stack-overflow/javascript/03_mutually_recursive_events.js");
    assert!(analyze("javascript", fixed).is_empty());
    let rust = include_str!(
        "../../../examples/shared-state/stack-overflow/rust/01_cyclic_graph_recursion.rs"
    );
    let lazy = rust.replace("1 + folder.borrow().children.iter().map(total_folders).sum::<usize>()","let children = folder.borrow(); let _pending = children.children.iter().map(total_folders); 1");
    assert_ne!(lazy, rust);
    assert!(analyze("rust", &lazy).is_empty());
}

#[test]
fn guarded_go_closure_resolves() {
    let fixed = include_str!(
        "../../../examples-fixed/shared-state/stack-overflow/go/01_dependency_cycle_recursion.go"
    );
    assert!(analyze("go", fixed).is_empty());
    assert_eq!(
        analyze(
            "go",
            &fixed.replace("visiting[name] = true", "visiting[pkg] = true")
        )
        .len(),
        1
    );
}

#[test]
fn remaining_budget_through_mutual_recursion() {
    let bounded = "function first(n){if(n<=0)return; next(n-1)} function next(n){ first(n) }";
    assert!(analyze("javascript", bounded).is_empty());
    assert_eq!(
        analyze("javascript", &bounded.replace("first(n) }", "first(3) }")).len(),
        1
    );
}

#[test]
fn receiver_identity_and_conditional_dispatch() {
    assert_eq!(
        analyze(
            "python",
            "class Tree:\n    def walk(self):\n        self.walk()"
        )
        .len(),
        1
    );
    assert!(analyze("javascript", "function loop(loop){loop()}").is_empty());
    assert!(analyze("go", "package main\nfunc worker(){go worker()}").is_empty());
    let deps = include_str!(
        "../../../examples/shared-state/stack-overflow/go/01_dependency_cycle_recursion.go"
    );
    assert!(analyze(
        "go",
        &deps.replace("driver\": {\"app\"", "driver\": {\"leaf\"")
    )
    .is_empty());
}

#[test]
fn bounded_branch_does_not_hide_unbounded_sibling() {
    let source =
        "function collect(n){ if(n===0){return collect(n)} if(n<=0)return; return collect(n-1); }";
    let hits = analyze("javascript", source);
    assert_eq!(hits.len(), 1);
    assert_eq!(
        &source[hits[0].trigger.start..hits[0].trigger.end],
        "collect(n)"
    );
}

#[test]
fn child_read_requires_cycle_evidence() {
    let walk = "def walk(node):\n    return walk(node['next'])\n";
    assert!(analyze("python", walk).is_empty());
    let cyclic = format!("{walk}\nroot = {{}}\nroot['next'] = root\nwalk(root)");
    let hits = analyze("python", &cyclic);
    assert_eq!(hits.len(), 1);
    assert!(hits[0]
        .evidence
        .iter()
        .any(|e| &cyclic[e.range.start..e.range.end] == "root['next'] = root"));
}
