use crate::model::{Function, Span};
use std::collections::HashMap;
use tree_sitter::Node;

/// Hard upper bound on AST nodes walked iteratively to prevent pathological
/// memory blowups on giant generated or minified files.
pub(crate) const MAX_AST_NODES: usize = 250_000;

/// Iterative pre-order traversal of all named AST nodes.
/// Never recurses on the call stack.
pub(crate) fn walk_iterative(root: Node<'_>) -> Vec<Node<'_>> {
    let mut result = Vec::new();
    let mut stack = vec![root];
    let mut children_buf = Vec::new();
    while let Some(node) = stack.pop() {
        result.push(node);
        if result.len() >= MAX_AST_NODES {
            break;
        }
        children_buf.clear();
        let mut cursor = node.walk();
        children_buf.extend(node.named_children(&mut cursor));
        for child in children_buf.drain(..).rev() {
            stack.push(child);
        }
    }
    result
}

fn is_callable(node: Node<'_>) -> bool {
    matches!(
        node.kind(),
        "function_declaration"
            | "function_expression"
            | "arrow_function"
            | "function_definition"
            | "function_item"
            | "closure_expression"
            | "func_literal"
            | "method_definition"
            | "method_declaration"
    )
}

/// Iterative traversal of named AST nodes within the current callable body
/// (does not descend into nested functions/closures). Never recurses.
pub(crate) fn local_nodes_iterative(root: Node<'_>) -> Vec<Node<'_>> {
    let mut result = Vec::new();
    let mut stack = Vec::new();
    let mut children_buf = Vec::new();
    {
        let mut cursor = root.walk();
        children_buf.extend(root.named_children(&mut cursor));
        for child in children_buf.drain(..).rev() {
            if !is_callable(child) {
                stack.push(child);
            }
        }
    }
    while let Some(node) = stack.pop() {
        result.push(node);
        if result.len() >= MAX_AST_NODES {
            break;
        }
        children_buf.clear();
        let mut cursor = node.walk();
        children_buf.extend(node.named_children(&mut cursor));
        for child in children_buf.drain(..).rev() {
            if !is_callable(child) {
                stack.push(child);
            }
        }
    }
    result
}

/// Find the innermost enclosing function for `span` using `functions` sorted by `range.start`.
pub(crate) fn owner_index(functions: &[Function], span: Span) -> Option<usize> {
    if functions.is_empty() {
        return None;
    }
    let upper = functions.partition_point(|f| f.range.start <= span.start);
    let mut best: Option<(usize, usize)> = None;
    for i in (0..upper).rev() {
        let f = &functions[i];
        if f.range.contains(span) {
            let len = f.range.len();
            if best.is_none_or(|(_, best_len)| len < best_len) {
                best = Some((i, len));
            }
        }
    }
    best.map(|(i, _)| i)
}

/// Phase-1 candidate buckets extracted in a single iterative pass over the AST.
/// Rules consult `FactIndex` to discover applicable functions/properties before
/// running Phase-2 verification and blast-radius calculation.
#[derive(Debug, Clone, Default)]
pub(crate) struct FactIndex {
    pub(crate) has_functions: bool,
    pub(crate) has_bindings: bool,
    pub(crate) has_writes: bool,
    pub(crate) has_calls: bool,
    pub(crate) has_async: bool,
    pub(crate) has_divisions: bool,
    pub(crate) has_loops: bool,
    pub(crate) has_returns: bool,
    pub(crate) has_indexing: bool,
    pub(crate) has_branches: bool,
    pub(crate) has_type_ops: bool,
    pub(crate) has_macros: bool,
    /// Map from node byte span to its AST nesting depth (for O(1) annotation depth lookup).
    pub(crate) depths: HashMap<Span, usize>,
}

impl FactIndex {
    pub(crate) fn build(root: Node<'_>) -> Self {
        let mut index = Self::default();
        let mut stack = vec![(root, 1usize)];
        let mut children_buf = Vec::new();
        let mut visited = 0usize;
        while let Some((node, depth)) = stack.pop() {
            visited += 1;
            if visited > MAX_AST_NODES {
                break;
            }
            let kind = node.kind();
            index.depths.entry(Span::of(node)).or_insert(depth);
            match kind {
                "function_declaration"
                | "function_expression"
                | "arrow_function"
                | "method_definition"
                | "function_definition"
                | "function_item"
                | "method_declaration"
                | "func_literal"
                | "closure_expression"
                | "lambda" => index.has_functions = true,
                "variable_declarator"
                | "variable_declaration"
                | "lexical_declaration"
                | "let_declaration"
                | "var_spec"
                | "const_spec"
                | "short_var_declaration"
                | "static_item" => index.has_bindings = true,
                "assignment_expression"
                | "augmented_assignment_expression"
                | "assignment_statement"
                | "compound_assignment_expr"
                | "update_expression"
                | "inc_statement"
                | "dec_statement"
                | "assignment"
                | "augmented_assignment" => index.has_writes = true,
                "call_expression" | "call" | "new_expression" => index.has_calls = true,
                "macro_definition" | "macro_invocation" => index.has_macros = true,
                "field_declaration" if node.child_by_field_name("name").is_none() => {
                    index.has_macros = true;
                }
                "await_expression" | "await" | "yield" | "yield_expression" | "go_statement"
                | "async" => index.has_async = true,
                "binary_expression" | "binary_operator" => {
                    index.has_divisions = true;
                }
                "for_statement" | "for_in_statement" | "for_expression" | "while_statement"
                | "while_expression" | "loop_expression" | "do_statement" => index.has_loops = true,
                "return_statement" | "return_expression" => index.has_returns = true,
                "subscript_expression" | "index_expression" | "subscript" => {
                    index.has_indexing = true;
                }
                "if_statement" | "if_expression" | "switch_statement" | "ternary_expression" => {
                    index.has_branches = true;
                }
                "as_expression"
                | "type_assertion"
                | "type_assertion_expression"
                | "boolean_operator"
                | "comparison_operator"
                | "member_expression"
                | "attribute" => index.has_type_ops = true,
                _ => {}
            }
            children_buf.clear();
            let mut cursor = node.walk();
            children_buf.extend(node.named_children(&mut cursor));
            for child in children_buf.drain(..).rev() {
                stack.push((child, depth + 1));
            }
        }
        index
    }

    pub(crate) fn depth_of(&self, span: Span) -> usize {
        self.depths.get(&span).copied().unwrap_or(1)
    }
}
