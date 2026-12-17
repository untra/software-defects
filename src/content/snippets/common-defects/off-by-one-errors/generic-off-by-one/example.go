// WRONG: <= indexes one past the slice -> panic
for i := 0; i <= len(xs); i++ {
    fmt.Println(xs[i])
}

// RIGHT: use <, or range
for _, x := range xs { fmt.Println(x) }