(new_expression
  constructor: (identifier) @_ctor
  (#any-of? @_ctor "DataView" "Uint8Array" "Int8Array" "Uint16Array" "Int16Array" "Uint32Array" "Int32Array" "Float32Array" "Float64Array" "BigInt64Array" "BigUint64Array")) @pointer_origin
(call_expression
  function: (member_expression
    property: (property_identifier) @_fn)
  (#any-of? @_fn "subarray" "get")) @pointer_origin
(variable_declarator
  value: (member_expression)) @pointer_origin
(required_parameter
  pattern: (identifier) @pointer_origin)

(call_expression
  function: (identifier) @_fn
  (#eq? @_fn "structuredClone")) @pointer_invalidation
(call_expression
  function: (member_expression
    property: (property_identifier) @_fn)
  (#any-of? @_fn "set" "fill" "copyWithin" "delete" "clear")) @pointer_invalidation
(assignment_expression
  left: [(identifier) (member_expression)]) @pointer_invalidation

(call_expression
  function: (member_expression
    property: (property_identifier) @_fn)
  (#any-of? @_fn "reduce" "push" "getUint8" "getUint16" "getUint32" "getInt8" "getInt16" "getInt32" "getFloat32" "getFloat64" "join")) @pointer_use
(member_expression) @pointer_use
