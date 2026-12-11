use crate::model::{Effect, Evidence, Finding, FindingAssessment, Span};
use crate::project::*;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::{Path, PathBuf};
use tree_sitter::Node;

pub(crate) const DEFECT: &str = "hermetic-failure";
const FAMILY: &str = "common-defects";
pub(crate) const NON_HERMETIC_TEST: &str = "non-hermetic-test";
pub(crate) const TEST_ONLY_RUNTIME_IMPORT: &str = "test-only-runtime-import";
const REACHABILITY: &str = "test-reachability";
const RUNTIME_EDGE: &str = "runtime-import-edge";
const DIRECT: &str = "direct";
const MAX_CALL_DEPTH: usize = 16;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Resource {
    Clock,
    HostPath,
    Environment,
    Network,
}
impl Resource {
    fn label(self) -> &'static str {
        match self {
            Self::Clock => "wall clock",
            Self::HostPath => "host directory",
            Self::Environment => "process environment",
            Self::Network => "default network transport",
        }
    }
    fn effect(self) -> Effect {
        match self {
            Self::Clock => Effect::Nondeterminism,
            Self::HostPath | Self::Environment => Effect::ExternalRead,
            Self::Network => Effect::ResourceAccess,
        }
    }
}

const ECMASCRIPT_AMBIENT: &[(&str, Resource)] = &[
    ("fetch", Resource::Network),
    ("globalThis.fetch", Resource::Network),
    ("Date.now", Resource::Clock),
    ("os.homedir", Resource::HostPath),
    ("os.tmpdir", Resource::HostPath),
    ("os.userInfo", Resource::HostPath),
    ("http.get", Resource::Network),
    ("http.request", Resource::Network),
    ("https.get", Resource::Network),
    ("https.request", Resource::Network),
    ("net.connect", Resource::Network),
    ("net.createConnection", Resource::Network),
];
const PYTHON_AMBIENT: &[(&str, Resource)] = &[
    ("pathlib.Path.home", Resource::HostPath),
    ("os.path.expanduser", Resource::HostPath),
    ("tempfile.gettempdir", Resource::HostPath),
    ("os.getenv", Resource::Environment),
    ("os.environ.get", Resource::Environment),
    ("time.time", Resource::Clock),
    ("time.time_ns", Resource::Clock),
    ("datetime.datetime.now", Resource::Clock),
    ("datetime.datetime.utcnow", Resource::Clock),
    ("datetime.datetime.today", Resource::Clock),
    ("datetime.date.today", Resource::Clock),
    ("requests.get", Resource::Network),
    ("requests.post", Resource::Network),
    ("requests.put", Resource::Network),
    ("requests.patch", Resource::Network),
    ("requests.delete", Resource::Network),
    ("requests.head", Resource::Network),
    ("requests.request", Resource::Network),
    ("urllib.request.urlopen", Resource::Network),
    ("http.client.HTTPConnection", Resource::Network),
    ("http.client.HTTPSConnection", Resource::Network),
    ("socket.create_connection", Resource::Network),
];
const GO_AMBIENT: &[(&str, Resource)] = &[
    ("time.Now", Resource::Clock),
    ("time.Since", Resource::Clock),
    ("time.Until", Resource::Clock),
    ("os.Getenv", Resource::Environment),
    ("os.LookupEnv", Resource::Environment),
    ("os.Environ", Resource::Environment),
    ("os.UserHomeDir", Resource::HostPath),
    ("os.UserConfigDir", Resource::HostPath),
    ("os.UserCacheDir", Resource::HostPath),
    ("os.TempDir", Resource::HostPath),
    ("net/http.Get", Resource::Network),
    ("net/http.Post", Resource::Network),
    ("net/http.Head", Resource::Network),
    ("net/http.PostForm", Resource::Network),
    ("net/http.DefaultClient", Resource::Network),
    ("net.Dial", Resource::Network),
    ("net.DialTimeout", Resource::Network),
];
const RUST_AMBIENT: &[(&str, Resource)] = &[
    ("std::time::SystemTime::now", Resource::Clock),
    ("std::time::Instant::now", Resource::Clock),
    ("chrono::Utc::now", Resource::Clock),
    ("chrono::Local::now", Resource::Clock),
    ("std::env::var", Resource::Environment),
    ("std::env::var_os", Resource::Environment),
    ("std::env::vars", Resource::Environment),
    ("std::env::home_dir", Resource::HostPath),
    ("std::env::temp_dir", Resource::HostPath),
    ("dirs::home_dir", Resource::HostPath),
    ("std::net::TcpStream::connect", Resource::Network),
    ("reqwest::get", Resource::Network),
    ("reqwest::blocking::get", Resource::Network),
];
const ECMASCRIPT_ENVIRONMENT: &str = "process.env";
const PYTHON_ENVIRONMENT: &str = "os.environ";
const ECMASCRIPT_CLOCK_CONSTRUCTOR: &str = "Date";
const HOST_PATH_VARIABLES: &[&str] = &[
    "HOME",
    "USERPROFILE",
    "TMPDIR",
    "TEMP",
    "TMP",
    "XDG_CONFIG_HOME",
    "XDG_CACHE_HOME",
    "XDG_DATA_HOME",
];
const ALL_VARIABLES: &str = "*";

const ECMASCRIPT_TEST_CALLEES: &[&str] = &["test", "it", "describe", "suite", "specify"];
const ECMASCRIPT_TEST_MODIFIERS: &[&str] = &["only", "concurrent", "serial"];
const ECMASCRIPT_TEST_MODULES: &[&str] = &[
    "node:test",
    "test",
    "vitest",
    "@jest/globals",
    "mocha",
    "bun:test",
];
const ECMASCRIPT_CLOCK_FAKES: &[&str] = &[
    "vi.useFakeTimers",
    "jest.useFakeTimers",
    "sinon.useFakeTimers",
    "mock.timers.enable",
    "@sinonjs/fake-timers.install",
    "@sinonjs/fake-timers.createClock",
];
const ECMASCRIPT_NETWORK_FAKES: &[&str] = &["nock", "setupServer"];
const ECMASCRIPT_PATCHES: &[&str] = &["mock.method", "vi.spyOn", "jest.spyOn", "sinon.stub"];
const ECMASCRIPT_GLOBAL_PATCHES: &[&str] = &["vi.stubGlobal"];
const ECMASCRIPT_ENV_STUBS: &[&str] = &["vi.stubEnv"];
const ECMASCRIPT_GLOBAL_OBJECTS: &[&str] = &["globalThis", "global", "window"];
const PYTHON_CLOCK_FAKES: &[&str] = &["freezegun.freeze_time", "time_machine.travel"];
const PYTHON_NETWORK_FAKES: &[&str] = &["responses.activate", "requests_mock.Mocker", "respx.mock"];
const PYTHON_FIXTURES: &[(&str, Resource)] = &[
    ("requests_mock", Resource::Network),
    ("httpx_mock", Resource::Network),
    ("freezer", Resource::Clock),
    ("time_machine", Resource::Clock),
];
const PYTHON_ATTRIBUTE_PATCHES: &[&str] = &["monkeypatch.setattr", "unittest.mock.patch.object"];
const PYTHON_TARGET_PATCHES: &[&str] = &["unittest.mock.patch", "monkeypatch.setattr"];
const PYTHON_ENV_STUBS: &[&str] = &["monkeypatch.setenv", "monkeypatch.delenv"];
const PYTHON_ENV_DICT_PATCH: &str = "unittest.mock.patch.dict";
const PYTHON_INTEGRATION_MARKERS: &[&str] = &["pytest.mark.integration", "pytest.mark.network"];
const PYTHON_MODULE_MARKER: &str = "pytestmark";
const PYTHON_TEST_PREFIX: &str = "test";
const PYTHON_TEST_CLASS_PREFIX: &str = "Test";
const PYTHON_TEST_CASE: &str = "TestCase";
const GO_CLOCK_FAKES: &[&str] = &["testing/synctest.Test", "testing/synctest.Run"];
const GO_TEST_ENV: &str = "Setenv";
const GO_TEST_PREFIXES: &[&str] = &["Test", "Benchmark", "Fuzz"];
const GO_TEST_PARAMETERS: &[&str] = &["testing.T", "testing.B", "testing.F", "testing.M"];
const GO_EXAMPLE_PREFIX: &str = "Example";
const GO_BUILD_CONSTRAINT: &str = "//go:build";
const INTEGRATION_TAG: &str = "integration";
const RUST_CLOCK_FAKES: &[&str] = &["tokio::time::pause"];
const RUST_TEST_ATTRIBUTE: &str = "test";
const RUST_IGNORE_ATTRIBUTE: &str = "ignore";

const PACKAGE_JSON: &str = "package.json";
const PACKAGE_ENTRY_KEYS: &[&str] = &["main", "exports", "bin"];
const DEFAULT_PACKAGE_ENTRY: &str = "index.js";
const RUNTIME_DEPENDENCY_KEYS: &[&str] =
    &["dependencies", "peerDependencies", "optionalDependencies"];
const DEVELOPMENT_DEPENDENCY_KEY: &str = "devDependencies";

const PYPROJECT: &str = "pyproject.toml";
const PYTHON_TEST_GROUPS: &[&str] = &["test", "tests", "testing", "dev", "development"];
const PYTHON_TEST_ONLY_MODULES: &[&str] = &["pytest", "_pytest"];
const PYTHON_TYPE_CHECKING: &str = "TYPE_CHECKING";

const GO_TESTING: &str = "testing";
const GO_MAIN_PACKAGE: &str = "main";
const GO_TEST_SUPPORT: &[&str] = &[
    "net/http/httptest",
    "testing/fstest",
    "testing/iotest",
    "testing/quick",
    "testing/slogtest",
    "testing/synctest",
];
struct Entry<'a> {
    module: usize,
    scope: Node<'a>,
    name: String,
    root: bool,
    ownership: Ownership,
}

#[derive(Default)]
struct Ownership {
    integration: bool,
    kinds: BTreeSet<Resource>,
    apis: BTreeSet<String>,
    variables: BTreeSet<String>,
}
impl Ownership {
    fn owns(&self, site: &Site) -> bool {
        self.integration
            || self.kinds.contains(&site.resource)
            || self.apis.contains(&site.api)
            || (site.resource == Resource::Environment
                && (self.variables.contains(ALL_VARIABLES)
                    || site
                        .variable
                        .as_ref()
                        .is_some_and(|v| self.variables.contains(v))))
            || (site.resource == Resource::HostPath
                && HOST_PATH_VARIABLES
                    .iter()
                    .any(|v| self.variables.contains(*v)))
    }
}

struct Site {
    range: Span,
    api: String,
    resource: Resource,
    variable: Option<String>,
}

impl<'a> Module<'a> {
    fn ambient(&self) -> &'static [(&'static str, Resource)] {
        match self.lang {
            Lang::JavaScript | Lang::TypeScript => ECMASCRIPT_AMBIENT,
            Lang::Python => PYTHON_AMBIENT,
            Lang::Go => GO_AMBIENT,
            Lang::Rust => RUST_AMBIENT,
        }
    }
    fn sites(&self, scope: Node<'a>, root: bool) -> Vec<Site> {
        let mut sites = vec![];
        let nodes = self.scope_nodes(scope, root);
        for &node in &nodes {
            if let Some(site) = self.site(node) {
                sites.push(site);
            }
        }
        for call in self.calls_in(&nodes) {
            if let Some(site) = self.call_site(&call) {
                sites.push(site);
            }
        }
        sites
    }
    fn site(&self, node: Node<'a>) -> Option<Site> {
        let lang = self.lang;
        let environment = match lang {
            Lang::JavaScript | Lang::TypeScript => Some(ECMASCRIPT_ENVIRONMENT),
            Lang::Python => Some(PYTHON_ENVIRONMENT),
            _ => None,
        };
        match node.kind() {
            "member_expression" | "subscript_expression" | "subscript" | "attribute" => {
                let object = node
                    .child_by_field_name("object")
                    .or_else(|| node.child_by_field_name("value"))?;
                let environment = environment?;
                if self.canonical(object).as_deref() != Some(environment) {
                    return None;
                }
                if node.parent().is_some_and(|p| {
                    matches!(
                        p.kind(),
                        "assignment_expression" | "assignment" | "augmented_assignment"
                    ) && p.child_by_field_name("left") == Some(node)
                }) {
                    return None;
                }
                let key = node
                    .child_by_field_name("property")
                    .or_else(|| node.child_by_field_name("attribute"))
                    .map(|p| self.text(p).to_string())
                    .or_else(|| {
                        node.child_by_field_name("index")
                            .or_else(|| node.child_by_field_name("subscript"))
                            .and_then(|i| literal(i, self.source.text))
                    });
                if lang == Lang::Python && node.kind() == "attribute" {
                    return None;
                }
                Some(Site {
                    range: Span::of(node),
                    api: environment.to_string(),
                    resource: Resource::Environment,
                    variable: key,
                })
            }
            "new_expression" if lang.ecmascript() => {
                let constructor = node.child_by_field_name("constructor")?;
                (self.text(constructor) == ECMASCRIPT_CLOCK_CONSTRUCTOR
                    && !self.shadowed(ECMASCRIPT_CLOCK_CONSTRUCTOR, node)
                    && arguments(node).is_empty())
                .then(|| Site {
                    range: Span::of(node),
                    api: format!("new {ECMASCRIPT_CLOCK_CONSTRUCTOR}"),
                    resource: Resource::Clock,
                    variable: None,
                })
            }
            "selector_expression" if lang == Lang::Go => {
                if node.parent().is_some_and(|p| {
                    p.kind() == "call_expression" && p.child_by_field_name("function") == Some(node)
                }) {
                    return None;
                }
                let api = self.canonical(node)?;
                let (_, resource) = self.ambient().iter().find(|(a, _)| *a == api)?;
                Some(Site {
                    range: Span::of(node),
                    api,
                    resource: *resource,
                    variable: None,
                })
            }
            _ => None,
        }
    }
    fn call_site(&self, call: &Call<'a>) -> Option<Site> {
        let api = self.canonical_text(&call.callee, call.at)?;
        let (_, resource) = self.ambient().iter().find(|(a, _)| *a == api)?;
        if *resource == Resource::Network && self.injected(call.at, call.args.first().copied()) {
            return None;
        }
        let variable = (*resource == Resource::Environment)
            .then(|| {
                call.args
                    .first()
                    .and_then(|a| literal(*a, self.source.text))
            })
            .flatten();
        Some(Site {
            range: call.range,
            api,
            resource: *resource,
            variable,
        })
    }
    fn injected(&self, site: Node<'a>, argument: Option<Node<'a>>) -> bool {
        let (Some(argument), Some(function)) = (argument, self.enclosing_function(site)) else {
            return false;
        };
        let names: BTreeSet<_> = parameters(function)
            .into_iter()
            .map(|p| self.text(p))
            .collect();
        walk(argument)
            .into_iter()
            .any(|n| n.kind() == "identifier" && names.contains(self.text(n)))
    }
}

fn entries<'a>(index: usize, module: &Module<'a>) -> Vec<Entry<'a>> {
    let mut found = vec![];
    let root = module.source.root;
    let file_integration = module.lang == Lang::Go
        && module
            .source
            .text
            .lines()
            .take_while(|l| !l.starts_with("package "))
            .any(|l| {
                l.trim_start().starts_with(GO_BUILD_CONSTRAINT)
                    && l.split(|c: char| !c.is_alphanumeric() && c != '_')
                        .any(|t| t == INTEGRATION_TAG)
            });
    if module.test_named {
        found.push((root, "module".to_string(), true));
    }
    for &node in &module.all {
        match (module.lang, node.kind()) {
            (Lang::Python, "function_definition") => {
                let Some(name) = node.child_by_field_name("name").map(|n| module.text(n)) else {
                    continue;
                };
                if !name.starts_with(PYTHON_TEST_PREFIX) {
                    continue;
                }
                let owner = node
                    .parent()
                    .filter(|p| p.kind() == "decorated_definition")
                    .unwrap_or(node)
                    .parent()
                    .and_then(|b| b.parent());
                let in_test_class = owner.is_some_and(|c| {
                    c.kind() == "class_definition"
                        && (c
                            .child_by_field_name("name")
                            .is_some_and(|n| module.text(n).starts_with(PYTHON_TEST_CLASS_PREFIX))
                            || c.child_by_field_name("superclasses")
                                .is_some_and(|s| module.text(s).contains(PYTHON_TEST_CASE)))
                });
                if module.enclosing_function(node).is_none()
                    && (owner.is_none_or(|o| o == root || o.kind() == "module") || in_test_class)
                {
                    found.push((node, name.to_string(), false));
                }
            }
            (Lang::Go, "function_declaration") => {
                let Some(name) = node.child_by_field_name("name").map(|n| module.text(n)) else {
                    continue;
                };
                let params = node
                    .child_by_field_name("parameters")
                    .map(|p| compact(module.text(p)))
                    .unwrap_or_default();
                let framework = GO_TEST_PREFIXES.iter().any(|p| {
                    name.strip_prefix(p)
                        .is_some_and(|rest| rest.chars().next().is_none_or(|c| !c.is_lowercase()))
                }) && GO_TEST_PARAMETERS.iter().any(|t| params.contains(t));
                let example = module.test_named && name.starts_with(GO_EXAMPLE_PREFIX);
                if framework || example || (name == "TestMain" && params.contains("testing.M")) {
                    found.push((node, name.to_string(), false));
                }
            }
            (Lang::Rust, "function_item") => {
                let attributes = rust_attributes(module, node);
                let name = node
                    .child_by_field_name("name")
                    .map(|n| module.text(n))
                    .unwrap_or("");
                let marked = attributes.iter().any(|a| {
                    a == RUST_TEST_ATTRIBUTE || a.ends_with(&format!("::{RUST_TEST_ATTRIBUTE}"))
                });
                let harnessless = module.test_named
                    && module.enclosing_function(node).is_none()
                    && name == "main";
                if marked || harnessless {
                    found.push((node, name.to_string(), false));
                }
            }
            (l, "call_expression") if l.ecmascript() => {
                if !ecmascript_test_call(module, node) {
                    continue;
                }
                let title = arguments(node)
                    .first()
                    .and_then(|a| literal(*a, module.source.text))
                    .unwrap_or_else(|| "test".into());
                for argument in arguments(node) {
                    if module.lang.functions().contains(&argument.kind()) {
                        found.push((argument, title.clone(), false));
                    }
                }
            }
            _ => {}
        }
    }
    found
        .into_iter()
        .map(|(scope, name, is_root)| {
            let mut ownership = ownership(module, scope, is_root);
            ownership.integration |= file_integration;
            Entry {
                module: index,
                scope,
                name,
                root: is_root,
                ownership,
            }
        })
        .collect()
}

fn ecmascript_test_call(module: &Module<'_>, node: Node<'_>) -> bool {
    let Some(callee) = node.child_by_field_name("function") else {
        return false;
    };
    let raw = compact(module.text(callee));
    let mut parts = raw.split('.');
    let head = parts.next().unwrap_or("");
    let modifiers: Vec<_> = parts.collect();
    if !ECMASCRIPT_TEST_CALLEES.contains(&head)
        || modifiers.len() > 1
        || modifiers
            .first()
            .is_some_and(|m| !ECMASCRIPT_TEST_MODIFIERS.contains(m))
    {
        return false;
    }
    match module.import(head, callee) {
        Some(import) => ECMASCRIPT_TEST_MODULES.contains(&import.module.as_str()),
        None => !module.shadowed(head, callee),
    }
}

fn rust_attributes(module: &Module<'_>, node: Node<'_>) -> Vec<String> {
    let mut out = vec![];
    let mut previous = node.prev_named_sibling();
    while let Some(p) = previous {
        match p.kind() {
            "attribute_item" => {
                let inner = p.named_child(0).map(|a| module.text(a)).unwrap_or("");
                let path = inner.split(['(', '=', ' ']).next().unwrap_or("").trim();
                out.push(path.to_string());
            }
            "line_comment" | "block_comment" => {}
            _ => break,
        }
        previous = p.prev_named_sibling();
    }
    out
}

fn ownership(module: &Module<'_>, scope: Node<'_>, root: bool) -> Ownership {
    let mut owned = Ownership::default();
    let mut nodes = module.scope_nodes(scope, root);
    if module.lang == Lang::Python {
        let mut ancestor = scope.parent();
        while let Some(a) = ancestor {
            if a.kind() == "decorated_definition" {
                nodes.extend(
                    a.named_children(&mut a.walk())
                        .filter(|c| c.kind() == "decorator")
                        .flat_map(walk),
                );
            }
            ancestor = a.parent();
        }
        for node in &module.all {
            if node.kind() == "assignment"
                && module.enclosing_function(*node).is_none()
                && node
                    .child_by_field_name("left")
                    .is_some_and(|l| module.text(l) == PYTHON_MODULE_MARKER)
            {
                nodes.extend(walk(*node));
            }
        }
        if !root {
            for p in parameters(scope) {
                if let Some((_, r)) = PYTHON_FIXTURES
                    .iter()
                    .find(|(name, _)| *name == module.text(p))
                {
                    owned.kinds.insert(*r);
                }
            }
        }
    }
    if module.lang == Lang::Rust
        && rust_attributes(module, scope)
            .iter()
            .any(|a| a == RUST_IGNORE_ATTRIBUTE)
    {
        owned.integration = true;
    }
    for &node in &nodes {
        if module.lang == Lang::Python
            && node.kind() == "attribute"
            && module
                .canonical(node)
                .is_some_and(|c| PYTHON_INTEGRATION_MARKERS.contains(&c.as_str()))
        {
            owned.integration = true;
        }
        {
            if node.kind() == "assignment_expression" && module.lang.ecmascript() {
                if let Some(left) = node.child_by_field_name("left") {
                    let target = compact(module.text(left));
                    if let Some((object, property)) = target.rsplit_once('.') {
                        if ECMASCRIPT_GLOBAL_OBJECTS.contains(&object) {
                            owned.apis.insert(property.to_string());
                        } else if module
                            .canonical(left)
                            .is_some_and(|c| c.starts_with(&format!("{ECMASCRIPT_ENVIRONMENT}.")))
                        {
                            owned.variables.insert(property.to_string());
                        }
                    }
                }
            }
        }
    }
    for call in module.calls_in(&nodes) {
        let callee = call.at;
        let raw = call.callee.clone();
        let canonical = module
            .canonical_text(&raw, callee)
            .unwrap_or_else(|| raw.clone());
        let callee_names = [raw.as_str(), canonical.as_str()];
        let is = |table: &[&str]| {
            callee_names.iter().any(|n| {
                table
                    .iter()
                    .any(|t| *n == *t || n.ends_with(&format!(".{t}")))
            })
        };
        let args = call.args.clone();
        let string_arg = |i: usize| args.get(i).and_then(|a| literal(*a, module.source.text));
        match module.lang {
            Lang::JavaScript | Lang::TypeScript => {
                if is(ECMASCRIPT_CLOCK_FAKES) {
                    owned.kinds.insert(Resource::Clock);
                } else if is(ECMASCRIPT_NETWORK_FAKES) {
                    owned.kinds.insert(Resource::Network);
                } else if is(ECMASCRIPT_PATCHES) {
                    if let (Some(object), Some(name)) = (args.first(), string_arg(1)) {
                        let object_name = compact(module.text(*object));
                        if ECMASCRIPT_GLOBAL_OBJECTS.contains(&object_name.as_str()) {
                            owned.apis.insert(name);
                        } else if let Some(c) = module.canonical(*object) {
                            owned.apis.insert(format!("{c}.{name}"));
                        }
                    }
                } else if is(ECMASCRIPT_GLOBAL_PATCHES) {
                    if let Some(name) = string_arg(0) {
                        owned.apis.insert(name);
                    }
                } else if is(ECMASCRIPT_ENV_STUBS) {
                    if let Some(name) = string_arg(0) {
                        owned.variables.insert(name);
                    }
                }
            }
            Lang::Python => {
                if is(PYTHON_CLOCK_FAKES) {
                    owned.kinds.insert(Resource::Clock);
                } else if is(PYTHON_NETWORK_FAKES) {
                    owned.kinds.insert(Resource::Network);
                } else if is(PYTHON_ENV_STUBS) {
                    if let Some(name) = string_arg(0) {
                        owned.variables.insert(name);
                    }
                } else if is(&[PYTHON_ENV_DICT_PATCH]) {
                    if args.first().and_then(|a| module.canonical(*a)).as_deref()
                        == Some(PYTHON_ENVIRONMENT)
                    {
                        owned.variables.insert(ALL_VARIABLES.into());
                    }
                } else if is(PYTHON_ATTRIBUTE_PATCHES) && args.len() >= 2 && string_arg(0).is_none()
                {
                    if let (Some(object), Some(name)) = (
                        args.first().and_then(|a| module.canonical(*a)),
                        string_arg(1),
                    ) {
                        owned.apis.insert(format!("{object}.{name}"));
                    }
                } else if is(PYTHON_TARGET_PATCHES) {
                    if let Some(target) = string_arg(0) {
                        owned.apis.insert(target);
                    }
                }
            }
            Lang::Go => {
                if is(GO_CLOCK_FAKES) {
                    owned.kinds.insert(Resource::Clock);
                } else if let Some((receiver, method)) = raw.rsplit_once('.') {
                    if method == GO_TEST_ENV && module.import(receiver, callee).is_none() {
                        if let Some(name) = string_arg(0) {
                            owned.variables.insert(name);
                        }
                    }
                }
            }
            Lang::Rust => {
                if callee_names.iter().any(|n| RUST_CLOCK_FAKES.contains(n)) {
                    owned.kinds.insert(Resource::Clock);
                }
            }
        }
    }
    owned
}

fn evidence(module: &Module<'_>, range: Span, rule_id: &str) -> Evidence {
    Evidence {
        uri: module.source.uri.to_string(),
        range,
        rule_id: rule_id.to_string(),
    }
}
fn rule_id(language: &str) -> String {
    format!("{language}.{FAMILY}.{DEFECT}")
}
fn owning_function(source: &Source<'_>, range: Span) -> Option<Span> {
    source
        .functions
        .iter()
        .filter(|f| f.contains(range))
        .min_by_key(|f| f.len())
        .copied()
}

fn finding(
    module: &Module<'_>,
    mechanism: &str,
    trigger: Span,
    effect: Effect,
    resolution: &str,
    explanation: String,
    call_path: Vec<Evidence>,
) -> Finding {
    let rule = rule_id(module.source.language);
    Finding {
        tier: crate::model::SignalTier::ObservableState,
        assessment: FindingAssessment::Candidate,
        shared_state: None,
        state_trace: None,
        division_risk: None,
        rule_id: rule.clone(),
        family: FAMILY.into(),
        compound: None,
        defect: DEFECT.into(),
        mechanism: Some(mechanism.into()),
        blast_radius: vec![],
        trigger,
        function: owning_function(module.source, trigger),
        effect,
        origin: DIRECT.into(),
        resolution: resolution.into(),
        explanation,
        evidence: vec![evidence(module, trigger, &rule)],
        call_path,
        related_cwes: crate::analysis::related_cwes(&rule),
    }
}

fn non_hermetic(project: &Project<'_>) -> Vec<(usize, Finding)> {
    let mut found: BTreeMap<(usize, Span), Finding> = BTreeMap::new();
    for (index, module) in project.modules.iter().enumerate() {
        let Some(module) = module else { continue };
        for entry in entries(index, module) {
            if entry.ownership.integration {
                continue;
            }
            let mut visited = BTreeSet::new();
            let mut queue = VecDeque::from([(
                entry.module,
                entry.scope,
                entry.root,
                Vec::<Evidence>::new(),
            )]);
            while let Some((current, scope, root, path)) = queue.pop_front() {
                if project.expired() {
                    return vec![];
                }
                if !visited.insert((current, Span::of(scope), root)) || path.len() > MAX_CALL_DEPTH
                {
                    continue;
                }
                let Some(here) = project.module(current) else {
                    continue;
                };
                for site in here.sites(scope, root) {
                    if entry.ownership.owns(&site) {
                        continue;
                    }
                    found.entry((current, site.range)).or_insert_with(|| {
                        let via = if path.is_empty() {
                            "directly".to_string()
                        } else {
                            format!("through {} call(s)", path.len())
                        };
                        finding(
                            here,
                            NON_HERMETIC_TEST,
                            site.range,
                            site.resource.effect(),
                            REACHABILITY,
                            format!(
                                "Test `{}` reaches {} ({}) {via}. Supply it from the test or declare the integration resource.",
                                entry.name,
                                site.api,
                                site.resource.label()
                            ),
                            path.clone(),
                        )
                    });
                }
                for call in here.calls(scope, root) {
                    if let Some((target, function)) = project.resolve_call(current, &call) {
                        let mut next = path.clone();
                        next.push(evidence(here, call.range, &rule_id(here.source.language)));
                        queue.push_back((target, function, false, next));
                    }
                }
            }
        }
    }
    found.into_iter().map(|((d, _), f)| (d, f)).collect()
}

fn is_test_module(module: &Module<'_>, index: usize) -> bool {
    module.test_named || !entries(index, module).is_empty()
}

fn package_name(specifier: &str) -> Option<String> {
    if specifier.starts_with('.')
        || specifier.starts_with('/')
        || specifier.starts_with(NODE_BUILTIN_PREFIX)
    {
        return None;
    }
    let mut parts = specifier.split('/');
    let first = parts.next()?;
    Some(if first.starts_with('@') {
        format!("{first}/{}", parts.next()?)
    } else {
        first.to_string()
    })
}

struct NodePackage {
    directory: PathBuf,
    development: BTreeSet<String>,
    entries: Vec<PathBuf>,
}

fn node_package(directory: &Path) -> Option<NodePackage> {
    let manifest: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(directory.join(PACKAGE_JSON)).ok()?).ok()?;
    let keys = |key: &str| -> BTreeSet<String> {
        manifest[key]
            .as_object()
            .map(|o| o.keys().cloned().collect())
            .unwrap_or_default()
    };
    let runtime: BTreeSet<String> = RUNTIME_DEPENDENCY_KEYS
        .iter()
        .flat_map(|k| keys(k))
        .collect();
    let development = keys(DEVELOPMENT_DEPENDENCY_KEY)
        .difference(&runtime)
        .cloned()
        .collect();
    let mut entries = vec![];
    fn strings(value: &serde_json::Value, out: &mut Vec<String>) {
        match value {
            serde_json::Value::String(s) => out.push(s.clone()),
            serde_json::Value::Object(o) => o.values().for_each(|v| strings(v, out)),
            serde_json::Value::Array(a) => a.iter().for_each(|v| strings(v, out)),
            _ => {}
        }
    }
    let mut declared = vec![];
    for key in PACKAGE_ENTRY_KEYS {
        strings(&manifest[*key], &mut declared);
    }
    if declared.is_empty() && directory.join(DEFAULT_PACKAGE_ENTRY).is_file() {
        declared.push(DEFAULT_PACKAGE_ENTRY.into());
    }
    for entry in declared {
        entries.push(normalize(&directory.join(entry)));
    }
    Some(NodePackage {
        directory: directory.to_path_buf(),
        development,
        entries,
    })
}

fn python_requirement(raw: &str) -> Option<String> {
    let name: String = raw
        .trim()
        .trim_matches(['"', '\''])
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        .collect();
    (!name.is_empty()).then(|| name.to_lowercase().replace(['-', '.'], "_"))
}

fn python_development(directory: &Path) -> BTreeSet<String> {
    let mut runtime = BTreeSet::new();
    let mut development: BTreeSet<String> = BTreeSet::new();
    let Ok(manifest) = std::fs::read_to_string(directory.join(PYPROJECT)) else {
        return PYTHON_TEST_ONLY_MODULES
            .iter()
            .map(|m| m.to_string())
            .collect();
    };
    let mut table = String::new();
    let mut array: Option<bool> = None;
    for line in manifest
        .lines()
        .map(|l| l.split('#').next().unwrap_or("").trim())
    {
        if let Some(development_array) = array {
            for item in line.split(',').filter_map(python_requirement) {
                if development_array {
                    development.insert(item);
                } else {
                    runtime.insert(item);
                }
            }
            if line.contains(']') {
                array = None;
            }
            continue;
        }
        if line.starts_with('[') {
            table = line.trim_matches(['[', ']']).trim().to_string();
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim().trim_matches('"');
        let value = value.trim();
        let development_table = table == "dependency-groups"
            || (table == "project.optional-dependencies" && PYTHON_TEST_GROUPS.contains(&key))
            || table == "tool.poetry.dev-dependencies"
            || (table.starts_with("tool.poetry.group.")
                && table.ends_with(".dependencies")
                && !table.contains(".main."));
        let runtime_table = (table == "project" && key == "dependencies")
            || table == "tool.poetry.dependencies"
            || (table == "project.optional-dependencies" && !PYTHON_TEST_GROUPS.contains(&key));
        if table.starts_with("tool.poetry") && (development_table || runtime_table) {
            if let Some(name) = python_requirement(key) {
                if development_table {
                    development.insert(name);
                } else {
                    runtime.insert(name);
                }
            }
            continue;
        }
        if !(development_table || runtime_table) || !value.starts_with('[') {
            continue;
        }
        for item in value
            .trim_start_matches('[')
            .split(',')
            .filter_map(|s| python_requirement(s.split(']').next().unwrap_or("")))
        {
            if development_table {
                development.insert(item);
            } else {
                runtime.insert(item);
            }
        }
        if !value.contains(']') {
            array = Some(development_table);
        }
    }
    development.extend(PYTHON_TEST_ONLY_MODULES.iter().map(|m| m.to_string()));
    development.difference(&runtime).cloned().collect()
}

fn runtime_imports(project: &Project<'_>) -> Vec<(usize, Finding)> {
    let mut found = vec![];
    let tests: Vec<bool> = project
        .modules
        .iter()
        .enumerate()
        .map(|(i, m)| m.as_ref().is_some_and(|m| is_test_module(m, i)))
        .collect();
    ecmascript_runtime_imports(project, &tests, &mut found);
    python_runtime_imports(project, &tests, &mut found);
    go_runtime_imports(project, &tests, &mut found);
    found
}

fn report_import(
    found: &mut Vec<(usize, Finding)>,
    project: &Project<'_>,
    index: usize,
    statement: Span,
    reason: String,
    path: Vec<Evidence>,
) {
    let Some(module) = project.module(index) else {
        return;
    };
    found.push((
        index,
        finding(
            module,
            TEST_ONLY_RUNTIME_IMPORT,
            statement,
            Effect::StructuralSignal,
            RUNTIME_EDGE,
            format!("Production code imports {reason}. The production artifact cannot rely on it."),
            path,
        ),
    ));
}

fn ecmascript_runtime_imports(
    project: &Project<'_>,
    tests: &[bool],
    found: &mut Vec<(usize, Finding)>,
) {
    let mut packages: BTreeMap<PathBuf, Option<NodePackage>> = BTreeMap::new();
    let mut reached: BTreeMap<usize, Vec<Evidence>> = BTreeMap::new();
    let mut queue = VecDeque::new();
    let loaded: BTreeSet<PathBuf> = project
        .modules
        .iter()
        .flatten()
        .filter_map(|m| m.path().map(normalize))
        .collect();
    for (index, module) in project.modules.iter().enumerate() {
        if project.expired() {
            return;
        }
        let Some(module) = module.as_ref().filter(|m| m.lang.ecmascript()) else {
            continue;
        };
        let Some(path) = module.path() else { continue };
        let Some(directory) = manifest_dir(path, PACKAGE_JSON) else {
            continue;
        };
        let package = packages
            .entry(directory.clone())
            .or_insert_with(|| node_package(&directory));
        let Some(package) = package.as_ref() else {
            continue;
        };
        let entry = if !package.entries.iter().any(|e| loaded.contains(e)) {
            !tests[index]
        } else {
            package.entries.iter().any(|e| *e == normalize(path))
        };
        if entry {
            queue.push_back((index, vec![]));
        }
    }
    while let Some((index, path)) = queue.pop_front() {
        if project.expired() {
            return;
        }
        if tests[index] || reached.contains_key(&index) {
            continue;
        }
        reached.insert(index, path.clone());
        let Some(module) = project.module(index) else {
            continue;
        };
        for import in edges(module) {
            for target in project.resolve_module(index, &import.module) {
                let mut next = path.clone();
                next.push(evidence(
                    module,
                    import.statement,
                    &rule_id(module.source.language),
                ));
                queue.push_back((target, next));
            }
        }
    }
    for (index, path) in reached {
        let Some(module) = project.module(index) else {
            continue;
        };
        let Some(directory) = module.path().and_then(|p| manifest_dir(p, PACKAGE_JSON)) else {
            continue;
        };
        let Some(Some(package)) = packages.get(&directory) else {
            continue;
        };
        let mut reported = BTreeSet::new();
        for import in edges(module) {
            if import.type_only {
                continue;
            }
            let Some(name) = package_name(&import.module) else {
                continue;
            };
            if package.development.contains(&name) && reported.insert(import.statement) {
                let manifest = package.directory.join(PACKAGE_JSON);
                let reason = format!(
                    "`{name}`, declared only in the devDependencies of {}",
                    manifest.display()
                );
                report_import(
                    found,
                    project,
                    index,
                    import.statement,
                    reason,
                    path.clone(),
                );
            }
        }
    }
}

fn edges(module: &Module<'_>) -> Vec<Import> {
    let mut out: Vec<Import> = vec![];
    let mut statements: BTreeMap<Span, (bool, String)> = BTreeMap::new();
    for import in &module.imports {
        let entry = statements
            .entry(import.statement)
            .or_insert((true, import.module.clone()));
        entry.0 &= import.type_only;
    }
    for (statement, (type_only, specifier)) in statements {
        out.push(Import {
            local: String::new(),
            module: specifier,
            symbol: None,
            statement,
            type_only,
        });
    }
    for &node in &module.all {
        let source = match node.kind() {
            "export_statement" => node
                .child_by_field_name("source")
                .and_then(|s| literal(s, module.source.text)),
            "call_expression" => {
                let callee = node.child_by_field_name("function");
                let dynamic = callee.is_some_and(|c| {
                    c.kind() == "import"
                        || (module.text(c) == REQUIRE && !module.shadowed(REQUIRE, node))
                });
                let declared = node
                    .parent()
                    .is_some_and(|p| p.kind() == "variable_declarator");
                (dynamic && !declared)
                    .then(|| {
                        arguments(node)
                            .first()
                            .and_then(|a| literal(*a, module.source.text))
                    })
                    .flatten()
            }
            _ => None,
        };
        if let Some(specifier) = source {
            let type_only = node.kind() == "export_statement"
                && compact(module.text(node)).starts_with("exporttype");
            out.push(Import {
                local: String::new(),
                module: specifier,
                symbol: None,
                statement: Span::of(node),
                type_only,
            });
        }
    }
    out
}

fn python_runtime_imports(
    project: &Project<'_>,
    tests: &[bool],
    found: &mut Vec<(usize, Finding)>,
) {
    let mut manifests: BTreeMap<PathBuf, BTreeSet<String>> = BTreeMap::new();
    for (index, module) in project.modules.iter().enumerate() {
        if project.expired() {
            return;
        }
        let Some(module) = module.as_ref().filter(|m| m.lang == Lang::Python) else {
            continue;
        };
        if tests[index] {
            continue;
        }
        let Some(path) = module.path() else { continue };
        let directory = manifest_dir(path, PYPROJECT)
            .unwrap_or_else(|| path.parent().unwrap_or(Path::new("")).to_path_buf());
        let development = manifests
            .entry(directory.clone())
            .or_insert_with(|| python_development(&directory))
            .clone();
        let mut reported = BTreeSet::new();
        for import in &module.imports {
            let top = import.module.split('.').next().unwrap_or("");
            if top.is_empty()
                || import.module.starts_with('.')
                || !development.contains(&top.to_lowercase())
            {
                continue;
            }
            let guarded = module.all.iter().any(|n| {
                n.kind() == "if_statement"
                    && Span::of(*n).contains(import.statement)
                    && n.child_by_field_name("condition")
                        .is_some_and(|c| module.text(c).contains(PYTHON_TYPE_CHECKING))
            });
            if !guarded && reported.insert(import.statement) {
                let reason = format!("`{top}`, a test framework or a dependency declared only in a {PYPROJECT} test or development group");
                report_import(found, project, index, import.statement, reason, vec![]);
            }
        }
    }
}

fn go_runtime_imports(project: &Project<'_>, tests: &[bool], found: &mut Vec<(usize, Finding)>) {
    let go: Vec<usize> = project
        .modules
        .iter()
        .enumerate()
        .filter(|(_, m)| m.as_ref().is_some_and(|m| m.lang == Lang::Go))
        .map(|(i, _)| i)
        .collect();
    let mut support_directories = BTreeSet::new();
    for &index in &go {
        if project.expired() {
            return;
        }
        let Some(module) = project.module(index) else {
            continue;
        };
        if tests[index] {
            continue;
        }
        if module.package.as_deref() != Some(GO_MAIN_PACKAGE)
            && module.imports.iter().any(|i| i.module == GO_TESTING)
        {
            if let Some(directory) = module.path().and_then(Path::parent) {
                support_directories.insert(directory.to_path_buf());
            }
        }
    }
    for &index in &go {
        if project.expired() {
            return;
        }
        let Some(module) = project.module(index) else {
            continue;
        };
        let Some(directory) = module.path().and_then(Path::parent) else {
            continue;
        };
        if tests[index] || support_directories.contains(directory) {
            continue;
        }
        for import in &module.imports {
            let support = GO_TEST_SUPPORT.contains(&import.module.as_str())
                || (import.module == GO_TESTING
                    && module.package.as_deref() == Some(GO_MAIN_PACKAGE))
                || project
                    .resolve_module(index, &import.module)
                    .iter()
                    .filter_map(|&t| project.module(t)?.path()?.parent().map(Path::to_path_buf))
                    .any(|d| support_directories.contains(&d));
            if support {
                let reason = format!("`{}`, a test-support package", import.module);
                report_import(found, project, index, import.statement, reason, vec![]);
            }
        }
    }
}

pub(crate) fn analyze(
    sources: &[Source<'_>],
    deadline: Option<std::time::Instant>,
) -> Vec<(usize, Finding)> {
    let project = Project::new(sources, deadline);
    if project.expired() {
        return vec![];
    }
    let mut found = non_hermetic(&project);
    found.extend(runtime_imports(&project));
    found
}
