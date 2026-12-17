[
  (function_declaration)
  (function_expression)
  (arrow_function)
  (method_definition)
] @resource_callable

(call_expression) @resource_call
(new_expression) @resource_new
(finally_clause) @resource_cleanup

[
  (as_expression)
  (non_null_expression)
  (satisfies_expression)
] @resource_assertion

[
  (for_statement)
  (for_in_statement)
  (while_statement)
  (do_statement)
] @resource_loop
