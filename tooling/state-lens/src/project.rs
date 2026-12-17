use crate::model::Span;
use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};
use tree_sitter::Node;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Lang {
    Go,
    JavaScript,
    TypeScript,
    Python,
    Rust,
}
impl Lang {
    pub(crate) fn of(name: &str) -> Option<Self> {
        Some(match name {
            "go" => Self::Go,
            "javascript" => Self::JavaScript,
            "typescript" => Self::TypeScript,
            "python" => Self::Python,
            "rust" => Self::Rust,
            _ => return None,
        })
    }
    pub(crate) fn ecmascript(self) -> bool {
        matches!(self, Self::JavaScript | Self::TypeScript)
    }
    pub(crate) fn separator(self) -> &'static str {
        if self == Self::Rust {
            "::"
        } else {
            "."
        }
    }
    pub(crate) fn functions(self) -> &'static [&'static str] {
        match self {
            Self::JavaScript | Self::TypeScript => &[
                "function_declaration",
                "generator_function_declaration",
                "function_expression",
                "function",
                "arrow_function",
                "method_definition",
            ],
            Self::Python => &["function_definition", "lambda"],
            Self::Go => &["function_declaration", "method_declaration", "func_literal"],
            Self::Rust => &["function_item", "closure_expression"],
        }
    }
    pub(crate) fn declarations(self) -> &'static [&'static str] {
        match self {
            Self::JavaScript | Self::TypeScript => &[
                "function_declaration",
                "generator_function_declaration",
                "class_declaration",
                "method_definition",
            ],
            Self::Python => &[
                "function_definition",
                "class_definition",
                "decorated_definition",
            ],
            Self::Go => &["function_declaration", "method_declaration"],
            Self::Rust => &["function_item", "impl_item", "trait_item", "mod_item"],
        }
    }
    pub(crate) fn calls(self) -> &'static [&'static str] {
        match self {
            Self::Python => &["call"],
            _ => &["call_expression"],
        }
    }
}

pub(crate) const GO_TEST_SUFFIX: &str = "_test.go";
pub(crate) const RUST_TEST_DIRECTORIES: &[&str] = &["tests", "benches"];
pub(crate) const CARGO_MANIFEST: &str = "Cargo.toml";
pub(crate) const RUST_TOKEN_TREE: &str = "token_tree";
pub(crate) const RUST_PATH_SEPARATOR: &str = "::";
pub(crate) const TEST_DIRECTORIES: &[&str] = &["test", "tests", "__tests__"];
pub(crate) const ECMASCRIPT_PROJECT_MARKERS: &[&str] = &["package.json", ".git"];
pub(crate) const PYTHON_PROJECT_MARKERS: &[&str] =
    &["pyproject.toml", "setup.py", "setup.cfg", ".git"];
pub(crate) const ECMASCRIPT_TEST_STEMS: &[&str] = &["test"];
pub(crate) const ECMASCRIPT_TEST_SUFFIXES: &[&str] = &[".test", "-test", "_test", ".spec"];
pub(crate) const ECMASCRIPT_TEST_PREFIXES: &[&str] = &["test-"];
pub(crate) const PYTHON_TEST_FILE_PREFIX: &str = "test_";
pub(crate) const PYTHON_TEST_FILE_SUFFIX: &str = "_test";
pub(crate) const PYTHON_CONFTEST: &str = "conftest";
pub(crate) const NODE_BUILTIN_PREFIX: &str = "node:";
pub(crate) const ECMASCRIPT_EXTENSIONS: &[&str] =
    &["js", "mjs", "cjs", "ts", "mts", "cts", "tsx", "jsx"];
pub(crate) const TYPESCRIPT_FOR_JAVASCRIPT: &[(&str, &str)] =
    &[("js", "ts"), ("mjs", "mts"), ("cjs", "cts")];
pub(crate) const REQUIRE: &str = "require";
pub(crate) const COMMONJS_EXPORTS: &[&str] = &["exports", "module.exports"];
pub(crate) const GO_MOD: &str = "go.mod";

pub(crate) struct Source<'a> {
    pub(crate) recursion_callables: &'a [Span],
    pub(crate) recursion_sites: &'a [Span],
    pub(crate) resource_sites: &'a [Span],
    pub uri: &'a str,
    pub path: Option<PathBuf>,
    pub language: &'a str,
    pub text: &'a str,
    pub root: Node<'a>,
    pub functions: Vec<Span>,
}

#[derive(Clone)]
pub(crate) struct Import {
    pub(crate) local: String,
    pub(crate) module: String,
    pub(crate) symbol: Option<String>,
    pub(crate) statement: Span,
    pub(crate) type_only: bool,
}

pub(crate) struct Module<'a> {
    pub(crate) lang: Lang,
    pub(crate) source: &'a Source<'a>,
    pub(crate) all: Vec<Node<'a>>,
    pub(crate) imports: Vec<Import>,
    pub(crate) bindings: Vec<(String, Span, usize)>,
    pub(crate) top: BTreeMap<String, Node<'a>>,
    pub(crate) package: Option<String>,
    pub(crate) test_named: bool,
}

pub(crate) struct Call<'a> {
    pub(crate) range: Span,
    pub(crate) callee: String,
    pub(crate) at: Node<'a>,
    pub(crate) args: Vec<Node<'a>>,
}

pub(crate) fn text<'s>(node: Node<'_>, source: &'s str) -> &'s str {
    &source[node.byte_range()]
}
pub(crate) fn walk(node: Node<'_>) -> Vec<Node<'_>> {
    let mut out = vec![];
    let mut stack = vec![node];
    while let Some(n) = stack.pop() {
        out.push(n);
        let mut cursor = n.walk();
        let children: Vec<_> = n.named_children(&mut cursor).collect();
        stack.extend(children.into_iter().rev());
    }
    out
}
pub(crate) fn literal(node: Node<'_>, source: &str) -> Option<String> {
    matches!(
        node.kind(),
        "string"
            | "interpreted_string_literal"
            | "raw_string_literal"
            | "string_literal"
            | "template_string"
    )
    .then(|| {
        text(node, source)
            .trim_matches(['"', '\'', '`'])
            .to_string()
    })
    .filter(|s| !s.contains("${"))
}
pub(crate) fn arguments(node: Node<'_>) -> Vec<Node<'_>> {
    node.child_by_field_name("arguments")
        .map(|a| {
            a.named_children(&mut a.walk())
                .filter(|n| n.kind() != "comment")
                .collect()
        })
        .unwrap_or_default()
}
pub(crate) fn compact(raw: &str) -> String {
    raw.chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .replace("?.", ".")
        .trim_start_matches("::")
        .to_string()
}
pub(crate) fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in path.components() {
        match c {
            Component::ParentDir => {
                out.pop();
            }
            Component::CurDir => {}
            other => out.push(other.as_os_str()),
        }
    }
    out
}
pub(crate) fn stem(path: &Path) -> &str {
    path.file_name()
        .and_then(|n| n.to_str())
        .and_then(|n| n.split('.').next())
        .unwrap_or("")
}
pub(crate) fn file_name(path: &Path) -> &str {
    path.file_name().and_then(|n| n.to_str()).unwrap_or("")
}
pub(crate) fn ancestor_named(path: &Path, names: &[&str], markers: &[&str]) -> bool {
    let Some(parent) = path.parent() else {
        return false;
    };
    let root = parent
        .ancestors()
        .find(|d| markers.iter().any(|m| d.join(m).exists()));
    let relative = match root {
        Some(root) => parent.strip_prefix(root).unwrap_or(parent),
        None => Path::new(parent.file_name().unwrap_or_default()),
    };
    relative
        .components()
        .any(|c| c.as_os_str().to_str().is_some_and(|c| names.contains(&c)))
}
pub(crate) fn manifest_dir(path: &Path, manifest: &str) -> Option<PathBuf> {
    path.ancestors()
        .skip(1)
        .find(|d| d.join(manifest).is_file())
        .map(Path::to_path_buf)
}

pub(crate) fn pattern_names<'a>(node: Node<'a>, out: &mut Vec<Node<'a>>) {
    match node.kind() {
        "identifier" | "shorthand_property_identifier_pattern" => out.push(node),
        "pair_pattern" => {
            if let Some(v) = node.child_by_field_name("value") {
                pattern_names(v, out);
            }
        }
        "assignment_pattern" | "object_assignment_pattern" => {
            if let Some(l) = node.child_by_field_name("left") {
                pattern_names(l, out);
            }
        }
        "default_parameter" | "typed_default_parameter" => {
            if let Some(n) = node.child_by_field_name("name") {
                pattern_names(n, out);
            }
        }
        "required_parameter" | "optional_parameter" | "parameter" => {
            if let Some(p) = node.child_by_field_name("pattern") {
                pattern_names(p, out);
            }
        }
        "parameter_declaration" | "variadic_parameter_declaration" => {
            for n in node.children_by_field_name("name", &mut node.walk()) {
                out.push(n);
            }
        }
        "typed_parameter" => {
            if let Some(n) = node.named_child(0) {
                pattern_names(n, out);
            }
        }
        "type_annotation" | "type_identifier" | "comment" => {}
        _ => {
            for child in node.named_children(&mut node.walk()) {
                pattern_names(child, out);
            }
        }
    }
}

pub(crate) fn parameters<'a>(function: Node<'a>) -> Vec<Node<'a>> {
    let mut out = vec![];
    for field in ["parameters", "parameter"] {
        if let Some(p) = function.child_by_field_name(field) {
            pattern_names(p, &mut out);
        }
    }
    out
}

impl<'a> Module<'a> {
    pub(crate) fn new(source: &'a Source<'a>) -> Option<Self> {
        let lang = Lang::of(source.language)?;
        let all = walk(source.root);
        let mut module = Self {
            lang,
            source,
            imports: vec![],
            bindings: vec![],
            top: BTreeMap::new(),
            package: None,
            test_named: false,
            all,
        };
        module.test_named = module.path().is_some_and(|p| test_named(lang, p));
        module.collect();
        Some(module)
    }
    pub(crate) fn path(&self) -> Option<&Path> {
        self.source.path.as_deref()
    }
    pub(crate) fn text(&self, node: Node<'_>) -> &'a str {
        text(node, self.source.text)
    }
    pub(crate) fn enclosing_function(&self, node: Node<'a>) -> Option<Node<'a>> {
        let mut n = node.parent();
        while let Some(p) = n {
            if self.lang.functions().contains(&p.kind()) {
                return Some(p);
            }
            n = p.parent();
        }
        None
    }
    pub(crate) fn scope_of(&self, node: Node<'a>) -> Span {
        self.enclosing_function(node)
            .map(Span::of)
            .unwrap_or(Span::of(self.source.root))
    }
    pub(crate) fn bind(&mut self, node: Node<'a>, scope: Span) {
        let name = self.text(node).to_string();
        self.bindings.push((name, scope, node.start_byte()));
    }
    pub(crate) fn collect(&mut self) {
        let all = self.all.clone();
        for node in all {
            match (self.lang, node.kind()) {
                (Lang::Go, "package_clause") => {
                    self.package = node.named_child(0).map(|n| self.text(n).to_string());
                }
                (_, k) if self.lang.functions().contains(&k) => {
                    let scope = Span::of(node);
                    for p in parameters(node) {
                        self.bind(p, scope);
                    }
                    if let Some(name) = node.child_by_field_name("name") {
                        let outer = self.scope_of(node);
                        if k != "method_definition" && k != "method_declaration" {
                            self.bind(name, outer);
                        }
                        let top_level = self.enclosing_function(node).is_none()
                            && !(self.lang == Lang::Rust
                                && ancestor_kind(node, &["impl_item", "trait_item"]));
                        if top_level && !matches!(k, "method_definition" | "method_declaration") {
                            self.top.insert(self.text(name).to_string(), node);
                        }
                    }
                }
                (l, "variable_declarator") if l.ecmascript() => self.declarator(node),
                (l, "assignment_expression") if l.ecmascript() => self.commonjs_export(node),
                (l, "import_statement") if l.ecmascript() => self.ecmascript_import(node),
                (Lang::Python, "assignment") | (Lang::Python, "for_statement") => {
                    if let Some(left) = node.child_by_field_name("left") {
                        let scope = self.scope_of(node);
                        let mut names = vec![];
                        pattern_names(left, &mut names);
                        for n in names {
                            self.bind(n, scope);
                        }
                    }
                }
                (Lang::Python, "import_statement" | "import_from_statement") => {
                    self.python_import(node)
                }
                (Lang::Go, "short_var_declaration" | "var_spec" | "range_clause") => {
                    let scope = self.scope_of(node);
                    for field in ["left", "name"] {
                        for target in node.children_by_field_name(field, &mut node.walk()) {
                            let mut names = vec![];
                            pattern_names(target, &mut names);
                            for n in names {
                                self.bind(n, scope);
                            }
                        }
                    }
                }
                (Lang::Go, "import_spec") => self.go_import(node),
                (Lang::Rust, "let_declaration") => {
                    if let Some(p) = node.child_by_field_name("pattern") {
                        let scope = self.scope_of(node);
                        let mut names = vec![];
                        pattern_names(p, &mut names);
                        for n in names {
                            self.bind(n, scope);
                        }
                    }
                }
                (Lang::Rust, "use_declaration") => {
                    if let Some(arg) = node.child_by_field_name("argument") {
                        self.rust_use(arg, "", Span::of(node));
                    }
                }
                _ => {}
            }
        }
    }
    pub(crate) fn declarator(&mut self, node: Node<'a>) {
        let (Some(name), value) = (
            node.child_by_field_name("name"),
            node.child_by_field_name("value"),
        ) else {
            return;
        };
        if let Some(module) = value.and_then(|v| self.require_target(v)) {
            let statement = Span::of(node.parent().unwrap_or(node));
            if name.kind() == "identifier" {
                self.imports.push(Import {
                    local: self.text(name).into(),
                    module,
                    symbol: None,
                    statement,
                    type_only: false,
                });
            } else {
                for property in walk(name) {
                    let (symbol, local) = match property.kind() {
                        "shorthand_property_identifier_pattern" => (property, property),
                        "pair_pattern" => match (
                            property.child_by_field_name("key"),
                            property.child_by_field_name("value"),
                        ) {
                            (Some(k), Some(v)) => (k, v),
                            _ => continue,
                        },
                        _ => continue,
                    };
                    self.imports.push(Import {
                        local: self.text(local).into(),
                        module: module.clone(),
                        symbol: Some(self.text(symbol).into()),
                        statement,
                        type_only: false,
                    });
                }
            }
            return;
        }
        let scope = self.scope_of(node);
        let mut names = vec![];
        pattern_names(name, &mut names);
        for n in names {
            self.bind(n, scope);
        }
        if let Some(v) = value.filter(|v| self.lang.functions().contains(&v.kind())) {
            if self.enclosing_function(node).is_none() && name.kind() == "identifier" {
                self.top.insert(self.text(name).into(), v);
            }
        }
    }
    pub(crate) fn require_target(&self, value: Node<'a>) -> Option<String> {
        if !self.lang.calls().contains(&value.kind()) {
            return None;
        }
        let callee = value.child_by_field_name("function")?;
        if self.text(callee) != REQUIRE || self.shadowed(REQUIRE, value) {
            return None;
        }
        literal(*arguments(value).first()?, self.source.text)
    }
    pub(crate) fn commonjs_export(&mut self, node: Node<'a>) {
        let (Some(left), Some(right)) = (
            node.child_by_field_name("left"),
            node.child_by_field_name("right"),
        ) else {
            return;
        };
        if left.kind() != "member_expression" || !self.lang.functions().contains(&right.kind()) {
            return;
        }
        let (Some(object), Some(property)) = (
            left.child_by_field_name("object"),
            left.child_by_field_name("property"),
        ) else {
            return;
        };
        if COMMONJS_EXPORTS.contains(&compact(self.text(object)).as_str()) {
            self.top.insert(self.text(property).into(), right);
        }
    }
    pub(crate) fn ecmascript_import(&mut self, node: Node<'a>) {
        let Some(source) = node
            .child_by_field_name("source")
            .and_then(|s| literal(s, self.source.text))
        else {
            return;
        };
        let statement = Span::of(node);
        let statement_type_only = compact(self.text(node)).starts_with("importtype")
            && !compact(self.text(node)).starts_with("importtypeof");
        let mut any = false;
        for n in walk(node) {
            let (local, symbol, type_only) = match n.kind() {
                "import_specifier" => {
                    let Some(name) = n.child_by_field_name("name") else {
                        continue;
                    };
                    let alias = n.child_by_field_name("alias").unwrap_or(name);
                    let spec_type = self.text(n).trim_start().starts_with("type ");
                    (alias, Some(self.text(name).to_string()), spec_type)
                }
                "namespace_import" => match n.named_child(0) {
                    Some(id) => (id, None, false),
                    None => continue,
                },
                "identifier" if n.parent().is_some_and(|p| p.kind() == "import_clause") => {
                    (n, None, false)
                }
                _ => continue,
            };
            any = true;
            self.imports.push(Import {
                local: self.text(local).into(),
                module: source.clone(),
                symbol,
                statement,
                type_only: statement_type_only || type_only,
            });
        }
        if !any {
            self.imports.push(Import {
                local: String::new(),
                module: source,
                symbol: None,
                statement,
                type_only: statement_type_only,
            });
        }
    }
    pub(crate) fn python_import(&mut self, node: Node<'a>) {
        let statement = Span::of(node);
        let module = node
            .child_by_field_name("module_name")
            .map(|m| compact(self.text(m)));
        for item in node.children_by_field_name("name", &mut node.walk()) {
            let (name, alias) = if item.kind() == "aliased_import" {
                (
                    item.child_by_field_name("name"),
                    item.child_by_field_name("alias"),
                )
            } else {
                (Some(item), None)
            };
            let Some(name) = name else { continue };
            let dotted = compact(self.text(name));
            let import = match &module {
                Some(module) => Import {
                    local: alias
                        .map(|a| self.text(a).to_string())
                        .unwrap_or_else(|| dotted.clone()),
                    module: module.clone(),
                    symbol: Some(dotted),
                    statement,
                    type_only: false,
                },
                None => Import {
                    local: alias
                        .map(|a| self.text(a).to_string())
                        .unwrap_or_else(|| dotted.split('.').next().unwrap_or("").to_string()),
                    module: if alias.is_some() {
                        dotted.clone()
                    } else {
                        dotted.split('.').next().unwrap_or("").to_string()
                    },
                    symbol: None,
                    statement,
                    type_only: false,
                },
            };
            self.imports.push(import);
        }
    }
    pub(crate) fn go_import(&mut self, node: Node<'a>) {
        let Some(path) = node
            .child_by_field_name("path")
            .and_then(|p| literal(p, self.source.text))
        else {
            return;
        };
        let local = node
            .child_by_field_name("name")
            .map(|n| self.text(n).to_string())
            .unwrap_or_else(|| path.rsplit('/').next().unwrap_or(&path).to_string());
        self.imports.push(Import {
            local,
            module: path,
            symbol: None,
            statement: Span::of(node),
            type_only: false,
        });
    }
    pub(crate) fn rust_use(&mut self, node: Node<'a>, prefix: &str, statement: Span) {
        let join = |a: &str, b: &str| {
            if a.is_empty() {
                b.to_string()
            } else {
                format!("{a}::{b}")
            }
        };
        match node.kind() {
            "scoped_use_list" => {
                let path = node
                    .child_by_field_name("path")
                    .map(|p| compact(self.text(p)))
                    .unwrap_or_default();
                if let Some(list) = node.child_by_field_name("list") {
                    for item in list.named_children(&mut list.walk()) {
                        self.rust_use(item, &join(prefix, &path), statement);
                    }
                }
            }
            "use_list" => {
                for item in node.named_children(&mut node.walk()) {
                    self.rust_use(item, prefix, statement);
                }
            }
            "use_as_clause" => {
                let (Some(path), Some(alias)) = (
                    node.child_by_field_name("path"),
                    node.child_by_field_name("alias"),
                ) else {
                    return;
                };
                let full = join(prefix, &compact(self.text(path)));
                self.push_rust(full, self.text(alias).to_string(), statement);
            }
            "scoped_identifier" | "identifier" | "crate" | "self" | "super" => {
                let full = join(prefix, &compact(self.text(node)));
                let local = full.rsplit("::").next().unwrap_or("").to_string();
                self.push_rust(full, local, statement);
            }
            _ => {}
        }
    }
    pub(crate) fn push_rust(&mut self, full: String, local: String, statement: Span) {
        let (module, symbol) = match full.rsplit_once("::") {
            Some((m, s)) => (m.to_string(), Some(s.to_string())),
            None => (full.clone(), None),
        };
        if local == "self" {
            let local = module.rsplit("::").next().unwrap_or("").to_string();
            self.imports.push(Import {
                local,
                module,
                symbol: None,
                statement,
                type_only: false,
            });
            return;
        }
        self.imports.push(Import {
            local,
            module,
            symbol,
            statement,
            type_only: false,
        });
    }
    pub(crate) fn shadowed(&self, name: &str, at: Node<'_>) -> bool {
        let at = Span::of(at);
        self.bindings
            .iter()
            .any(|(n, scope, start)| n == name && scope.contains(at) && *start <= at.start)
    }
    pub(crate) fn import(&self, local: &str, at: Node<'_>) -> Option<&Import> {
        if self.shadowed(local, at) {
            return None;
        }
        self.imports
            .iter()
            .find(|i| i.local == local && !i.local.is_empty())
    }
    pub(crate) fn qualified(&self, import: &Import) -> String {
        let module = import
            .module
            .strip_prefix(NODE_BUILTIN_PREFIX)
            .unwrap_or(&import.module);
        match &import.symbol {
            Some(symbol) => format!("{module}{}{symbol}", self.lang.separator()),
            None => module.to_string(),
        }
    }
    pub(crate) fn canonical(&self, node: Node<'_>) -> Option<String> {
        self.canonical_text(&compact(self.text(node)), node)
    }
    pub(crate) fn canonical_text(&self, raw: &str, node: Node<'_>) -> Option<String> {
        let raw = raw.to_string();
        let separator = self.lang.separator();
        let (head, rest) = match raw.split_once(separator) {
            Some((h, r)) => (h, Some(r)),
            None => (raw.as_str(), None),
        };
        if let Some(import) = self.import(head, node) {
            let base = self.qualified(import);
            return Some(match rest {
                Some(rest) => format!("{base}{separator}{rest}"),
                None => base,
            });
        }
        if self.shadowed(head, node) {
            return None;
        }
        Some(raw)
    }
    pub(crate) fn scope_nodes(&self, scope: Node<'a>, root: bool) -> Vec<Node<'a>> {
        if !root {
            return walk(scope);
        }
        let mut out = vec![];
        let mut stack = vec![scope];
        while let Some(n) = stack.pop() {
            if n != scope && self.lang.declarations().contains(&n.kind()) {
                continue;
            }
            out.push(n);
            let children: Vec<_> = n.named_children(&mut n.walk()).collect();
            stack.extend(children.into_iter().rev());
        }
        out
    }
    pub(crate) fn calls(&self, scope: Node<'a>, root: bool) -> Vec<Call<'a>> {
        self.calls_in(&self.scope_nodes(scope, root))
    }
    pub(crate) fn calls_in(&self, nodes: &[Node<'a>]) -> Vec<Call<'a>> {
        let mut calls = vec![];
        for &node in nodes {
            if self.lang.calls().contains(&node.kind()) {
                if let Some(callee) = node.child_by_field_name("function") {
                    calls.push(Call {
                        range: Span::of(node),
                        callee: compact(self.text(callee)),
                        at: callee,
                        args: arguments(node),
                    });
                }
            } else if self.lang == Lang::Rust && node.kind() == RUST_TOKEN_TREE {
                calls.extend(self.macro_calls(node));
            }
        }
        calls
    }
    pub(crate) fn macro_calls(&self, tree: Node<'a>) -> Vec<Call<'a>> {
        let mut calls = vec![];
        let mut path: Vec<Node<'a>> = vec![];
        let mut joined = true;
        let mut cursor = tree.walk();
        for child in tree.children(&mut cursor) {
            match child.kind() {
                "identifier" | "crate" | "self" | "super" if joined => {
                    path.push(child);
                    joined = false;
                }
                RUST_PATH_SEPARATOR if !path.is_empty() && !joined => joined = true,
                RUST_TOKEN_TREE
                    if !path.is_empty() && !joined && self.text(child).starts_with('(') =>
                {
                    let first = path[0];
                    calls.push(Call {
                        range: Span {
                            start: first.start_byte(),
                            end: child.end_byte(),
                        },
                        callee: path
                            .iter()
                            .map(|n| self.text(*n))
                            .collect::<Vec<_>>()
                            .join(RUST_PATH_SEPARATOR),
                        at: first,
                        args: child.named_children(&mut child.walk()).collect(),
                    });
                    path.clear();
                    joined = true;
                }
                _ => {
                    path.clear();
                    joined = true;
                    if child.kind() == "identifier" {
                        path.push(child);
                        joined = false;
                    }
                }
            }
        }
        calls
    }
}

pub(crate) fn ancestor_kind(node: Node<'_>, kinds: &[&str]) -> bool {
    let mut n = node.parent();
    while let Some(p) = n {
        if kinds.contains(&p.kind()) {
            return true;
        }
        n = p.parent();
    }
    false
}

pub(crate) fn test_named(lang: Lang, path: &Path) -> bool {
    let name = file_name(path);
    match lang {
        Lang::Go => name.ends_with(GO_TEST_SUFFIX),
        Lang::Python => {
            let stem = stem(path);
            stem.starts_with(PYTHON_TEST_FILE_PREFIX)
                || stem.ends_with(PYTHON_TEST_FILE_SUFFIX)
                || stem == PYTHON_CONFTEST
                || ancestor_named(path, TEST_DIRECTORIES, PYTHON_PROJECT_MARKERS)
        }
        Lang::JavaScript | Lang::TypeScript => {
            let base = name.rsplit_once('.').map(|(b, _)| b).unwrap_or(name);
            ECMASCRIPT_TEST_STEMS.contains(&base)
                || ECMASCRIPT_TEST_SUFFIXES.iter().any(|s| base.ends_with(s))
                || ECMASCRIPT_TEST_PREFIXES.iter().any(|p| base.starts_with(p))
                || ancestor_named(path, TEST_DIRECTORIES, ECMASCRIPT_PROJECT_MARKERS)
        }
        Lang::Rust => path
            .parent()
            .filter(|p| {
                p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| RUST_TEST_DIRECTORIES.contains(&n))
            })
            .and_then(Path::parent)
            .is_some_and(|crate_dir| crate_dir.join(CARGO_MANIFEST).is_file()),
    }
}

pub(crate) struct Project<'a> {
    deadline: Option<std::time::Instant>,
    pub(crate) modules: Vec<Option<Module<'a>>>,
}

impl<'a> Project<'a> {
    pub(crate) fn new(sources: &'a [Source<'a>], deadline: Option<std::time::Instant>) -> Self {
        let mut project = Self {
            modules: Vec::new(),
            deadline,
        };
        for source in sources {
            if project.expired() {
                break;
            }
            project.modules.push(Module::new(source));
        }
        project
    }
    pub(crate) fn expired(&self) -> bool {
        self.deadline
            .is_some_and(|end| std::time::Instant::now() >= end)
    }

    pub(crate) fn module(&self, index: usize) -> Option<&Module<'a>> {
        self.modules.get(index).and_then(Option::as_ref)
    }
    pub(crate) fn find_path(&self, candidates: &[PathBuf], lang: Lang) -> Vec<usize> {
        let wanted: Vec<_> = candidates.iter().map(|c| normalize(c)).collect();
        self.modules
            .iter()
            .enumerate()
            .filter_map(|(i, m)| {
                let m = m.as_ref()?;
                let same_family = m.lang == lang || (m.lang.ecmascript() && lang.ecmascript());
                (same_family
                    && m.path()
                        .is_some_and(|p| wanted.iter().any(|w| *w == normalize(p))))
                .then_some(i)
            })
            .collect()
    }
    pub(crate) fn resolve_module(&self, from: usize, specifier: &str) -> Vec<usize> {
        let Some(module) = self.module(from) else {
            return vec![];
        };
        let Some(path) = module.path() else {
            return vec![];
        };
        let Some(directory) = path.parent() else {
            return vec![];
        };
        match module.lang {
            Lang::JavaScript | Lang::TypeScript => {
                if !specifier.starts_with('.') {
                    return vec![];
                }
                let base = normalize(&directory.join(specifier));
                let mut candidates = vec![base.clone()];
                for ext in ECMASCRIPT_EXTENSIONS {
                    candidates.push(PathBuf::from(format!("{}.{ext}", base.display())));
                    candidates.push(base.join(format!("index.{ext}")));
                }
                for (js, ts) in TYPESCRIPT_FOR_JAVASCRIPT {
                    if base.extension().is_some_and(|e| e == *js) {
                        candidates.push(base.with_extension(ts));
                    }
                }
                self.find_path(&candidates, module.lang)
            }
            Lang::Python => {
                let level = specifier.chars().take_while(|c| *c == '.').count();
                let parts: Vec<_> = specifier[level..]
                    .split('.')
                    .filter(|p| !p.is_empty())
                    .collect();
                let bases: Vec<PathBuf> = if level > 0 {
                    let mut base = directory.to_path_buf();
                    for _ in 1..level {
                        base.pop();
                    }
                    vec![base]
                } else {
                    directory.ancestors().map(Path::to_path_buf).collect()
                };
                for base in bases {
                    let joined = parts.iter().fold(base.clone(), |b, p| b.join(p));
                    let found = self.find_path(
                        &[joined.with_extension("py"), joined.join("__init__.py")],
                        Lang::Python,
                    );
                    if !found.is_empty() {
                        return found;
                    }
                }
                vec![]
            }
            Lang::Go => {
                let Some(root) = manifest_dir(path, GO_MOD) else {
                    return vec![];
                };
                let Some(name) = go_module_name(&root) else {
                    return vec![];
                };
                let target = if specifier == name {
                    root.clone()
                } else if let Some(rest) = specifier.strip_prefix(&format!("{name}/")) {
                    root.join(rest)
                } else {
                    return vec![];
                };
                self.go_package(&target, None, false)
            }
            Lang::Rust => vec![],
        }
    }
    pub(crate) fn go_package(
        &self,
        directory: &Path,
        package: Option<&str>,
        tests: bool,
    ) -> Vec<usize> {
        self.modules
            .iter()
            .enumerate()
            .filter_map(|(i, m)| {
                let m = m.as_ref()?;
                let p = m.path()?;
                (m.lang == Lang::Go
                    && p.parent() == Some(directory)
                    && (tests || !m.test_named)
                    && package.is_none_or(|pkg| m.package.as_deref() == Some(pkg)))
                .then_some(i)
            })
            .collect()
    }
    pub(crate) fn rust_path(&self, from: usize, segments: &[String]) -> Vec<usize> {
        let Some(module) = self.module(from) else {
            return vec![];
        };
        let Some(path) = module.path() else {
            return vec![];
        };
        let Some(first) = segments.first() else {
            return vec![];
        };
        if matches!(first.as_str(), "self" | "super") {
            return vec![from];
        }
        let Some(crate_dir) = manifest_dir(path, CARGO_MANIFEST) else {
            return vec![];
        };
        let crate_name = rust_crate_name(&crate_dir);
        let source_dir = crate_dir.join("src");
        let modules: &[String] =
            if first == "crate" || Some(first.as_str()) == crate_name.as_deref() {
                &segments[1..]
            } else {
                let declared = module.all.iter().any(|n| {
                    n.kind() == "mod_item"
                        && n.child_by_field_name("body").is_none()
                        && n.child_by_field_name("name")
                            .is_some_and(|m| module.text(m) == first)
                });
                if !declared {
                    return vec![];
                }
                let directory = path.parent().unwrap_or(Path::new(""));
                let candidates = [
                    directory.join(format!("{first}.rs")),
                    directory.join(first).join("mod.rs"),
                ];
                let found = self.find_path(&candidates, Lang::Rust);
                return if segments.len() == 1 {
                    found
                } else {
                    found
                        .into_iter()
                        .flat_map(|f| self.rust_path(f, &segments[1..]))
                        .collect()
                };
            };
        if modules.is_empty() {
            return self.find_path(
                &[source_dir.join("lib.rs"), source_dir.join("main.rs")],
                Lang::Rust,
            );
        }
        let joined = modules.iter().fold(source_dir, |b, p| b.join(p));
        self.find_path(
            &[joined.with_extension("rs"), joined.join("mod.rs")],
            Lang::Rust,
        )
    }
    pub(crate) fn function_in(&self, modules: &[usize], name: &str) -> Option<(usize, Node<'a>)> {
        modules
            .iter()
            .find_map(|&m| self.module(m)?.top.get(name).map(|n| (m, *n)))
    }
    pub(crate) fn resolve_call(&self, from: usize, call: &Call<'a>) -> Option<(usize, Node<'a>)> {
        let module = self.module(from)?;
        let callee = call.at;
        let raw = call.callee.clone();
        let separator = module.lang.separator();
        let segments: Vec<String> = raw.split(separator).map(str::to_string).collect();
        let head = segments.first()?.as_str();
        if segments.len() == 1 {
            if let Some(import) = module.import(head, callee) {
                let symbol = import.symbol.clone()?;
                let targets = if module.lang == Lang::Rust {
                    let mut path: Vec<String> =
                        import.module.split("::").map(str::to_string).collect();
                    path.retain(|s| !s.is_empty());
                    self.rust_path(from, &path)
                } else {
                    self.resolve_module(from, &import.module)
                };
                return self.function_in(&targets, &symbol);
            }
            if module.shadowed(head, callee) && !module.top.contains_key(head) {
                return None;
            }
            if let Some(node) = module.top.get(head) {
                return Some((from, *node));
            }
            if module.lang == Lang::Go {
                let directory = module.path()?.parent()?;
                let siblings = self.go_package(directory, module.package.as_deref(), true);
                return self.function_in(&siblings, head);
            }
            return None;
        }
        let name = segments.last()?.clone();
        if module.lang == Lang::Rust {
            let mut path: Vec<String> = segments[..segments.len() - 1].to_vec();
            if let Some(import) = module.import(head, callee) {
                let mut expanded: Vec<String> = module
                    .qualified(import)
                    .split("::")
                    .map(str::to_string)
                    .collect();
                expanded.extend(path.drain(1..));
                path = expanded;
            }
            return self.function_in(&self.rust_path(from, &path), &name);
        }
        if segments.len() != 2 {
            return None;
        }
        let import = module.import(head, callee)?;
        if import.symbol.is_some() && module.lang != Lang::Python {
            return None;
        }
        let target = match (&import.symbol, module.lang) {
            (Some(symbol), Lang::Python) => format!("{}.{symbol}", import.module),
            _ => import.module.clone(),
        };
        self.function_in(&self.resolve_module(from, &target), &name)
    }
}

pub(crate) fn go_module_name(root: &Path) -> Option<String> {
    std::fs::read_to_string(root.join(GO_MOD))
        .ok()?
        .lines()
        .find_map(|l| l.trim().strip_prefix("module "))
        .map(|m| m.trim().trim_matches('"').to_string())
}
pub(crate) fn rust_crate_name(crate_dir: &Path) -> Option<String> {
    let manifest = std::fs::read_to_string(crate_dir.join(CARGO_MANIFEST)).ok()?;
    let mut in_package = false;
    for line in manifest.lines().map(str::trim) {
        if line.starts_with('[') {
            in_package = line == "[package]";
        } else if in_package {
            if let Some(value) = line.strip_prefix("name") {
                let value = value
                    .trim_start()
                    .strip_prefix('=')?
                    .trim()
                    .trim_matches('"');
                return Some(value.replace('-', "_"));
            }
        }
    }
    None
}
