(call_expression
  function: (scoped_identifier
    name: (identifier) @_fn)
  (#any-of? @_fn "into_raw" "clone" "downgrade")) @pointer_origin
(call_expression
  function: (field_expression
    field: (field_identifier) @_fn)
  (#any-of? @_fn "as_ptr" "as_mut_ptr" "get")) @pointer_origin
(reference_expression) @pointer_origin

(call_expression
  function: (scoped_identifier
    name: (identifier) @_fn)
  (#eq? @_fn "from_raw")) @pointer_invalidation
(call_expression
  function: (identifier) @_fn
  (#eq? @_fn "drop")) @pointer_invalidation
(call_expression
  function: (field_expression
    field: (field_identifier) @_fn)
  (#any-of? @_fn "push" "insert" "remove" "clear" "resize")) @pointer_invalidation

(unary_expression "*") @pointer_use
(call_expression
  function: (field_expression
    field: (field_identifier) @_fn)
  (#any-of? @_fn "upgrade" "borrow" "borrow_mut")) @pointer_use
