use crate::model::*;
use crate::project::{arguments, literal, text, walk, Lang};
use std::collections::BTreeMap;
use tree_sitter::Node;

const RECIPE: &str = "retained-replay-position";

/// Match a small, straight-line parser grammar. Repeated metavariables must
/// resolve to the same identifier; extra statements invalidate the summary.
fn captures(node: Node<'_>, source: &str, grammar: &str) -> Option<BTreeMap<String, String>> {
    let mut pending = vec![node];
    let mut pattern = grammar.split_whitespace().filter(|token| *token != ";");
    let mut unit_step = false;
    let mut bindings = BTreeMap::new();
    while let Some(token) = pending.pop() {
        if token.kind().contains("comment") {
            continue;
        }
        if token.child_count() > 0
            && !matches!(
                token.kind(),
                "string" | "interpreted_string_literal" | "char_literal"
            )
        {
            pending.extend(
                (0..token.child_count())
                    .rev()
                    .filter_map(|index| token.child(index)),
            );
            continue;
        }
        let value = text(token, source);
        if unit_step {
            if value != "1" {
                return None;
            }
            unit_step = false;
            continue;
        }
        if value == ";" {
            continue;
        }
        let expected = pattern.next()?;
        if expected == "INCREMENT" {
            match value {
                "++" => continue,
                "+=" => {
                    unit_step = true;
                    continue;
                }
                _ => return None,
            }
        }
        if let Some(variable) = expected.strip_prefix('$') {
            if !token.kind().contains("identifier") && !matches!(value, "self" | "this") {
                return None;
            }
            if bindings
                .insert(variable.to_owned(), value.to_owned())
                .is_some_and(|old| old != value)
            {
                return None;
            }
        } else if expected != value
            && !(expected == "DELIMITER" && matches!(value, "\"=\"" | "'='"))
        {
            return None;
        }
    }
    (pattern.next().is_none() && !unit_step).then_some(bindings)
}

fn parser_grammar(lang: Lang) -> &'static str {
    match lang {
        Lang::Go => {
            "{ $p := $r . $positions
            for _ , $item := range $args {
                $key , $value , _ := strings . Cut ( $item , DELIMITER )
                $p [ $key ] INCREMENT
                $n := $p [ $key ]
                if $n > $r . $ledger [ $key ] {
                    $r . $dest = append ( $r . $dest , $value )
                    $r . $ledger [ $key ] = $n } } }"
        }
        Lang::Rust => {
            "{
                let $p = & mut self . $positions ;
            for $item in $args {
                let ( $key , $value ) = $item . split_once ( DELIMITER ) . unwrap ( ) ;
                let $n = $advance ( $p , $key ) ;
                let $prefix = self . $ledger . entry ( $key ) . or_default ( ) ;
                if $n > * $prefix { self . $dest . push ( $value ) ; * $prefix = $n ; } } }"
        }
        Lang::Python => {
            "$p = $r . $positions
            for $item in $args :
                $key , $value = $item . split ( DELIMITER , 1 )
                $n = $advance ( $p , $key )
                if $n > $r . $ledger . get ( $key , 0 ) :
                    $r . $dest . append ( $value )
                    $r . $ledger [ $key ] = $n"
        }
        _ => {
            "{
                const $p = this . $positions ;
            for ( const $item of $args ) {
                const [ $key , $value ] = $item . split ( DELIMITER ) ;
                const $n = $advance ( $p , $key ) ;
                if ( $n > ( this . $ledger . get ( $key ) ?? 0 ) ) {
                    this . $dest . push ( $value ) ;
                    this . $ledger . set ( $key , $n ) ; } } }"
        }
    }
}

fn literal_batch(call: Node<'_>, source: &str) -> Option<Vec<String>> {
    let args = arguments(call);
    let [batch] = args.as_slice() else {
        return None;
    };
    let raw = text(*batch, source)
        .trim_start_matches('&')
        .trim_start_matches("[]string");
    let items = raw
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .or_else(|| raw.strip_prefix('{').and_then(|s| s.strip_suffix('}')))?;
    let values: Vec<_> = walk(*batch)
        .into_iter()
        .filter_map(|n| literal(n, source))
        .collect();
    (values.len() == items.split(',').count()
        && items.split(',').zip(&values).all(|(item, value)| {
            let item = item.trim();
            (item == format!("\"{value}\"") || item == format!("'{value}'")) && value.contains('=')
        }))
    .then_some(values)
}

fn statement(node: Node<'_>) -> Node<'_> {
    node.parent()
        .filter(|n| n.kind() == "expression_statement")
        .unwrap_or(node)
}

type Bindings = BTreeMap<String, String>;

fn go_receiver(method: Node<'_>, source: &str) -> Option<Bindings> {
    captures(
        method.child_by_field_name("receiver")?,
        source,
        "( $r * $owner )",
    )
}

fn counter_body(lang: Lang) -> &'static str {
    match lang {
        Lang::Rust => "{ let $slot = $map . entry ( $key ) . or_default ( ) ; * $slot += 1 ; * $slot }",
        Lang::Python => "$map [ $key ] = $map . get ( $key , 0 ) + 1 return $map [ $key ]",
        Lang::JavaScript | Lang::TypeScript => "{ const $next = ( $map . get ( $key ) ?? 0 ) + 1 ; $map . set ( $key , $next ) ; return $next ; }",
        Lang::Go => "{ $map [ $key ] INCREMENT return $map [ $key ] }",
    }
}

fn local_counter<'a>(name: &str, nodes: &[Node<'a>], source: &str, lang: Lang) -> Option<Node<'a>> {
    let mut functions = nodes.iter().copied().filter(|n| {
        lang.functions().contains(&n.kind())
            && n.parent().is_some_and(|parent| parent.parent().is_none())
            && n.child_by_field_name("name")
                .is_some_and(|id| text(id, source) == name)
    });
    let function = functions.next()?;
    if functions.next().is_some() {
        return None;
    }
    let params = match lang {
        Lang::Rust => "( $map : & mut HashMap < & str , usize > , $key : & ' static str )",
        Lang::TypeScript => "( $map : Map < string , number > , $key : string )",
        Lang::Go => "( $map map [ string ] int , $key string )",
        _ => "( $map , $key )",
    };
    let params = captures(function.child_by_field_name("parameters")?, source, params)?;
    let body = function.child_by_field_name("body")?;
    let writes = captures(body, source, counter_body(lang))?;
    (params["map"] == writes["map"] && params["key"] == writes["key"]).then_some(body)
}

fn parser_summary<'a>(
    method: Node<'a>,
    body: Node<'a>,
    nodes: &[Node<'a>],
    source: &str,
    lang: Lang,
) -> Option<(Bindings, Node<'a>, Option<Node<'a>>)> {
    if let Some(bindings) = captures(body, source, parser_grammar(lang)) {
        let counter = match bindings.get("advance") {
            Some(name) => Some(local_counter(name, nodes, source, lang)?),
            None => None,
        };
        return Some((bindings, method, counter));
    }
    if lang != Lang::Go {
        return None;
    }
    let mut caller = captures(
        body,
        source,
        "{ $p := $r . $positions for _ , $item := range $args {
            $key , $value , _ := strings . Cut ( $item , DELIMITER )
            $r . $helper ( $p , $key , $value ) } }",
    )?;
    let receiver = go_receiver(method, source)?;
    let helper = nodes.iter().copied().find(|n| {
        n.kind() == "method_declaration"
            && n.child_by_field_name("name")
                .is_some_and(|name| text(name, source) == caller["helper"])
            && go_receiver(*n, source).is_some_and(|r| r["owner"] == receiver["owner"])
    })?;
    let params = captures(
        helper.child_by_field_name("parameters")?,
        source,
        "( $p map [ string ] int , $key , $value string )",
    )?;
    let writes = captures(
        helper.child_by_field_name("body")?,
        source,
        "{ $p [ $key ] INCREMENT $n := $p [ $key ]
            if $n > $r . $ledger [ $key ] {
                $r . $dest = append ( $r . $dest , $value )
                $r . $ledger [ $key ] = $n } }",
    )?;
    if ["p", "key", "value"]
        .iter()
        .any(|k| params[*k] != writes[*k])
        || writes["r"] != go_receiver(helper, source)?["r"]
    {
        return None;
    }
    caller.insert("ledger".into(), writes["ledger"].clone());
    Some((caller, helper, None))
}

fn fresh_fields(
    method: Node<'_>,
    nodes: &[Node<'_>],
    lang: Lang,
    source: &str,
    owner: &str,
    fields: &Bindings,
) -> bool {
    let field_body = method.parent();
    match lang {
        Lang::Go => true, // Both map allocations are checked at the composite literal.
        Lang::Rust => nodes.iter().any(|n| {
            n.kind() == "struct_item"
                && n.child_by_field_name("name")
                    .is_some_and(|name| text(name, source) == owner)
                && n.prev_named_sibling().is_some_and(|attr| {
                    captures(attr, source, "# [ derive ( Default ) ]").is_some()
                })
                && n.child_by_field_name("body").is_some_and(|body| {
                    ["positions", "ledger"].iter().all(|field| {
                        walk(body).iter().any(|n| {
                            n.kind() == "field_declaration"
                                && captures(
                                    *n,
                                    source,
                                    "$field : HashMap < & ' static str , usize >",
                                )
                                .is_some_and(|names| names["field"] == fields[*field])
                        })
                    })
                })
        }),
        Lang::Python => field_body.is_some_and(|body| {
            body.named_children(&mut body.walk()).any(|n| {
                n.child_by_field_name("name")
                    .is_some_and(|name| text(name, source) == "__init__")
                    && n.child_by_field_name("body")
                        .and_then(|b| {
                            captures(
                                b,
                                source,
                                "$r . $positions = { } $r . $ledger = { } $r . $dest = [ ]",
                            )
                        })
                        .is_some_and(|names| {
                            ["positions", "ledger", "dest"]
                                .iter()
                                .all(|f| names[*f] == fields[*f])
                        })
            })
        }),
        Lang::JavaScript | Lang::TypeScript => field_body.is_some_and(|body| {
            let members: Vec<_> = body.named_children(&mut body.walk()).collect();
            let map = if lang == Lang::TypeScript {
                "$field = new Map < string , number > ( )"
            } else {
                "$field = new Map ( )"
            };
            !members.iter().any(|n| {
                n.child_by_field_name("name")
                    .is_some_and(|name| text(name, source) == "constructor")
            }) && ["positions", "ledger"].iter().all(|field| {
                members.iter().any(|n| {
                    captures(*n, source, map).is_some_and(|names| names["field"] == fields[*field])
                })
            })
        }),
    }
}

pub(crate) fn detect(root: Node<'_>, source: &str, report: &mut DocumentReport) {
    if root.has_error() {
        return;
    }
    let Some(lang) = Lang::of(&report.language) else {
        return;
    };
    let nodes = walk(root);
    for method in nodes
        .iter()
        .copied()
        .filter(|n| lang.functions().contains(&n.kind()))
    {
        let Some(body) = method.child_by_field_name("body") else {
            continue;
        };
        let Some((bindings, writer, counter)) = parser_summary(method, body, &nodes, source, lang)
        else {
            continue;
        };
        if bindings["positions"] == bindings["ledger"] {
            continue;
        }
        let Some(parameters) = method.child_by_field_name("parameters") else {
            continue;
        };
        let formal = match lang {
            Lang::Go => "( $args [ ] string )",
            Lang::Rust => "( & mut self , $args : & [ & ' static str ] )",
            Lang::Python => "( $r , $args )",
            Lang::JavaScript => "( $args )",
            Lang::TypeScript => "( $args : string [ ] )",
        };
        let Some(formals) = captures(parameters, source, formal) else {
            continue;
        };
        if bindings["args"] != formals["args"]
            || (lang == Lang::Python && bindings["r"] != formals["r"])
            || (lang == Lang::Go
                && go_receiver(method, source).is_none_or(|r| r["r"] != bindings["r"]))
        {
            continue;
        }
        let Some(name) = method.child_by_field_name("name").map(|n| text(n, source)) else {
            continue;
        };
        let owner = if lang == Lang::Go {
            method
                .child_by_field_name("receiver")
                .and_then(|n| walk(n).into_iter().find(|n| n.kind() == "type_identifier"))
        } else {
            let container = std::iter::successors(method.parent(), |n| n.parent()).find(|n| {
                matches!(
                    n.kind(),
                    "class_definition" | "class_declaration" | "impl_item"
                )
            });
            container.and_then(|n| {
                n.child_by_field_name(if lang == Lang::Rust { "type" } else { "name" })
            })
        };
        let Some(owner) = owner.map(|n| text(n, source)) else {
            continue;
        };
        if !fresh_fields(method, &nodes, lang, source, owner, &bindings) {
            continue;
        }
        for first in nodes
            .iter()
            .copied()
            .filter(|n| lang.calls().contains(&n.kind()))
        {
            let Some(callee) = first.child_by_field_name("function") else {
                continue;
            };
            let Some((receiver, called)) = text(callee, source).split_once('.') else {
                continue;
            };
            if called != name {
                continue;
            }
            let stmt = statement(first);
            let Some(init) = stmt.prev_named_sibling() else {
                continue;
            };
            let declaration: String = text(init, source).split_whitespace().collect();
            let initialized = match lang {
                Lang::Rust => declaration == format!("letmut{receiver}={owner}::default();"),
                Lang::Go => {
                    let position = format!("{}:make(map[string]int)", bindings["positions"]);
                    let ledger = format!("{}:make(map[string]int)", bindings["ledger"]);
                    [
                        format!("{position},{ledger}"),
                        format!("{ledger},{position}"),
                    ]
                    .iter()
                    .any(|fields| declaration == format!("{receiver}:={owner}{{{fields}}}"))
                }
                Lang::Python => declaration == format!("{receiver}={owner}()"),
                _ => declaration.trim_end_matches(';') == format!("const{receiver}=new{owner}()"),
            };
            if !initialized {
                continue;
            }
            let Some(next) = stmt.next_named_sibling() else {
                continue;
            };
            let second = next
                .named_child(0)
                .filter(|n| lang.calls().contains(&n.kind()))
                .unwrap_or(next);
            if !lang.calls().contains(&second.kind())
                || second
                    .child_by_field_name("function")
                    .map(|n| text(n, source))
                    != Some(text(callee, source))
            {
                continue;
            }
            let (Some(prefix), Some(batch)) =
                (literal_batch(first, source), literal_batch(second, source))
            else {
                continue;
            };
            if prefix.is_empty() || !batch.starts_with(&prefix) {
                continue;
            }
            let body_nodes = walk(writer.child_by_field_name("body").unwrap());
            let Some(branch) = body_nodes
                .iter()
                .find(|n| matches!(n.kind(), "if_statement" | "if_expression"))
            else {
                continue;
            };
            let Some(condition) = branch.child_by_field_name("condition") else {
                continue;
            };
            let range = Span::of(condition);
            let id = format!(
                "{}.compound-defects.data-corruption.{RECIPE}",
                report.language
            );
            let evidence = |node, rule_id: String| Evidence {
                uri: report.uri.clone(),
                range: Span::of(node),
                rule_id,
            };
            let ingredients = [
                evidence(
                    body.named_child(0).unwrap_or(body),
                    format!(
                        "{}.shared-state.cross-boundary-state-exposure",
                        report.language
                    ),
                ),
                evidence(
                    condition,
                    format!(
                        "{}.unstructured-state.lack-of-input-validation",
                        report.language
                    ),
                ),
            ];
            let mut trail = ingredients.to_vec();
            for node in [init, first, second] {
                trail.push(evidence(node, id.clone()));
            }
            let counter_nodes = counter.map(walk);
            let increment = counter_nodes
                .as_ref()
                .unwrap_or(&body_nodes)
                .iter()
                .find(|n| {
                    (matches!(n.kind(), "inc_statement" | "compound_assignment_expr")
                        || (n.kind() == "assignment_statement" && text(**n, source).contains("+=")))
                        || ((n.kind() == "call_expression" || n.kind() == "assignment")
                            && (counter.is_some() || n.end_byte() < condition.start_byte())
                            && (text(**n, source).contains(".set(")
                                || n.child_by_field_name("left")
                                    .is_some_and(|lhs| lhs.kind() == "subscript")))
                });
            let Some(write) = increment else { continue };
            trail.push(evidence(*write, id.clone()));
            if writer != method {
                if let Some(call) = walk(body).into_iter().find(|n| {
                    n.kind() == "call_expression"
                        && n.child_by_field_name("function").is_some_and(|f| {
                            text(f, source).ends_with(&format!(".{}", bindings["helper"]))
                        })
                }) {
                    trail.push(evidence(call, id.clone()));
                }
            }
            let Some(append) = branch
                .child_by_field_name("consequence")
                .into_iter()
                .flat_map(walk)
                .find(|n| {
                    matches!(n.kind(), "call" | "call_expression")
                        && n.child_by_field_name("function").is_some_and(|f| {
                            let name = text(f, source);
                            name == "append" || name.ends_with(".append") || name.ends_with(".push")
                        })
                })
            else {
                continue;
            };
            trail.push(evidence(append, id.clone()));
            let ingredient_specs = [
                (
                    &ingredients[0],
                    "shared-state",
                    "cross-boundary-state-exposure",
                    Span::of(method),
                    "Retained per-key position state crosses parse calls on the same receiver.",
                    vec!["CWE-488".into()],
                ),
                (
                    &ingredients[1],
                    "unstructured-state",
                    "lack-of-input-validation",
                    Span::of(writer),
                    "Unchecked parse-relative ordinal admits values when retained position exceeds the applied prefix.",
                    vec!["CWE-20".into()],
                ),
            ];
            for (ev, family, defect, func, explanation, cwes) in ingredient_specs {
                report.findings.push(Finding {
                    tier: SignalTier::CompoundOrConfirmed,
                    assessment: FindingAssessment::Candidate,
                    state_trace: None,
                    shared_state: None,
                    division_risk: None,
                    rule_id: ev.rule_id.clone(),
                    family: family.into(),
                    defect: defect.into(),
                    mechanism: None,
                    compound: None,
                    blast_radius: vec![ev.range],
                    trigger: ev.range,
                    function: Some(func),
                    effect: Effect::StructuralSignal,
                    origin: "direct".into(),
                    resolution: "local-replay".into(),
                    explanation: explanation.into(),
                    evidence: vec![ev.clone()],
                    call_path: vec![],
                    related_cwes: cwes,
                });
            }
            report.findings.push(Finding {
                tier: SignalTier::CompoundOrConfirmed,
                assessment: FindingAssessment::Candidate,
                state_trace: None,
                shared_state: None,
                division_risk: None,
                rule_id: id,
                family: "compound-defects".into(),
                defect: RECIPE.into(),
                mechanism: Some(RECIPE.into()),
                compound: Some(Compound { class: "data-corruption".into(), category: "semantic-corruption".into(), ingredients }),
                blast_radius: vec![range],
                trigger: range,
                function: Some(Span::of(writer)),
                effect: Effect::StructuralSignal,
                origin: "direct".into(),
                resolution: "local-replay".into(),
                explanation: "The second parse replays the first batch on the same receiver. Its retained per-key position exceeds the applied prefix and admits the value again.".into(),
                evidence: trail,
                call_path: vec![],
                related_cwes: vec!["CWE-682".into()],
            });
        }
    }
}

pub(crate) fn parameter_write<'a>(
    body: Node<'a>,
    source: &str,
    lang: Lang,
) -> Option<(Node<'a>, String)> {
    if !lang.ecmascript() && lang != Lang::Rust {
        return None;
    }
    let grammar = counter_body(lang);
    let bindings = captures(body, source, grammar).or_else(|| {
        let alias = if lang == Lang::Rust {
            "let $map = $input ;"
        } else {
            "const $map = $input ;"
        };
        let (_, operations) = grammar.split_once('{')?;
        captures(body, source, &format!("{{ {alias} {operations}"))
    })?;
    let write = walk(body).into_iter().find(|n| match lang {
        Lang::Rust => n.kind() == "compound_assignment_expr",
        _ => {
            n.kind() == "call_expression"
                && n.child_by_field_name("function")
                    .is_some_and(|callee| text(callee, source).ends_with(".set"))
        }
    })?;
    Some((
        write,
        bindings.get("input").unwrap_or(&bindings["map"]).clone(),
    ))
}

pub(crate) fn javascript_map_argument(
    function: Node<'_>,
    parameter: usize,
    nodes: &[Node<'_>],
    source: &str,
    binding_at: impl Fn(&str, Span) -> Option<Span>,
) -> bool {
    let Some(definition) = function.child_by_field_name("name") else {
        return false;
    };
    let name = text(definition, source);
    let mut observed = false;
    for call in nodes
        .iter()
        .copied()
        .filter(|n| n.kind() == "call_expression")
    {
        if call
            .child_by_field_name("function")
            .is_none_or(|f| text(f, source) != name)
        {
            continue;
        }
        let args = arguments(call);
        let Some(argument) = args.get(parameter).copied() else {
            return false;
        };
        let Some(span) = binding_at(text(argument, source), Span::of(argument)) else {
            return false;
        };
        let Some(declarator) = nodes.iter().find(|n| {
            n.kind() == "variable_declarator"
                && n.child_by_field_name("name")
                    .is_some_and(|id| Span::of(id) == span)
        }) else {
            return false;
        };
        let Some(value) = declarator.child_by_field_name("value") else {
            return false;
        };
        let Some(declaration) = declarator.parent() else {
            return false;
        };
        if declaration.child(0).is_none_or(|n| n.kind() != "const")
            || binding_at("Map", span).is_some()
        {
            return false;
        }
        let allocation = match value.kind() {
            "new_expression" => captures(value, source, "new Map ( )").is_some(),
            "member_expression" => {
                let Some(field) = captures(value, source, "this . $field") else {
                    return false;
                };
                std::iter::successors(call.parent(), |n| n.parent())
                    .find(|n| n.kind() == "class_body")
                    .is_some_and(|body| {
                        body.named_children(&mut body.walk()).any(|n| {
                            captures(n, source, "$field = new Map ( )")
                                .is_some_and(|member| member["field"] == field["field"])
                        })
                    })
            }
            _ => false,
        };
        if !allocation {
            return false;
        }
        observed = true;
    }
    observed
}
