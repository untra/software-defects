// SMELL: one goroutine per item -> millions of goroutines, OOM
for _, job := range jobs {
    go process(job)              // nothing bounds the fan-out
}

// RIGHT: a buffered channel caps concurrency
sem := make(chan struct{}, 16)   // at most 16 in flight
for _, job := range jobs {
    sem <- struct{}{}
    go func(j Job) { defer func() { <-sem }(); process(j) }(job)
}