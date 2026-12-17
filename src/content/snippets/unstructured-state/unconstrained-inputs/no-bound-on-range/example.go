// WRONG: trust a count from the wire, then allocate it
n := req.Count                 // int from an untrusted client
buf := make([]byte, n)         // n negative -> panic; n huge -> OOM

// RIGHT: validate the range before allocating
if n < 0 || n > maxCount {
    return fmt.Errorf("count out of range: %d", n)
}
buf := make([]byte, n)