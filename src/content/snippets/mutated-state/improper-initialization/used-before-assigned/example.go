// SMELL: the zero value of a map is nil, and writing to nil panics
var counts map[string]int          // nil, not empty
counts["a"]++                      // panic: assignment to entry in nil map

// RIGHT: make() gives a real, writable map
counts := make(map[string]int)     // initialized
counts["a"]++                      // 1

// (reading a nil map is fine -- it's the WRITE that needs init)