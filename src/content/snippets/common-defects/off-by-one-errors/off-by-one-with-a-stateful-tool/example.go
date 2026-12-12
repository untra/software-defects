// STATEFUL TOOL: a manual index drives the loop past the slice
i := 0
for i <= len(xs) {           // <= indexes one past the slice
    fmt.Println(xs[i])       // panic: index out of range
    i++
}

// RIGHT: range owns the bound
for _, x := range xs { fmt.Println(x) }