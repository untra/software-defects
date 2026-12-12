// SMELL: slices share the same backing array
a := []int{1, 2, 3}
b := a[:2]
b = append(b, 99)     // writes into a's backing array
// a is now [1 2 99]

// RIGHT: copy into a fresh slice when you need independence
b := make([]int, 2)
copy(b, a[:2])
b = append(b, 99)     // a is untouched