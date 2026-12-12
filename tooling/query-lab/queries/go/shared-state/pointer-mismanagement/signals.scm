(unary_expression operator: "&") @pointer_origin
(parameter_declaration type: (pointer_type)) @pointer_origin
(index_expression) @pointer_origin

(call_expression
  function: (identifier) @_fn
  (#eq? @_fn "append")) @pointer_invalidation
(assignment_statement
  left: (expression_list (identifier))
  right: (expression_list (unary_expression operator: "&"))) @pointer_invalidation

(selector_expression) @pointer_use
(unary_expression operator: "*") @pointer_use
