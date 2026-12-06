// SMELL: spin-retry with no backoff -> two goroutines livelock
for !tryAcquire() {
    release()
    // immediately retry, in perfect step with the other
}

// RIGHT: exponential backoff with jitter
for attempt := 0; !tryAcquire(); attempt++ {
    release()
    d := time.Duration(1<<attempt)*time.Millisecond + jitter()
    time.Sleep(d)
}