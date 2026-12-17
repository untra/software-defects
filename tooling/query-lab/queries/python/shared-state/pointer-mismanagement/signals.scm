(call
  function: (identifier) @_fn
  (#eq? @_fn "memoryview")) @pointer_origin
(call
  function: (attribute
    attribute: (identifier) @_fn)
  (#any-of? @_fn "WeakValueDictionary" "ref")) @pointer_origin
(parameters
  (identifier) @pointer_origin)

(call
  function: (attribute
    attribute: (identifier) @_fn)
  (#any-of? @_fn "extend" "append" "clear" "pop" "release")) @pointer_invalidation
(delete_statement) @pointer_invalidation
(with_statement) @pointer_invalidation
(assignment
  left: (identifier)) @pointer_invalidation

(subscript) @pointer_use
(call
  function: (attribute
    attribute: (identifier) @_fn)
  (#eq? @_fn "get")) @pointer_use
