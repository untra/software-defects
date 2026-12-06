// SMELL: no timeout -- a stalled peer hangs the caller forever
resp, err := http.Get(url)            // can block indefinitely

// RIGHT: bound every network call with a context deadline
ctx, cancel := context.WithTimeout(ctx, 2*time.Second)
defer cancel()
req, _ := http.NewRequestWithContext(ctx, "GET", url, nil)
resp, err := http.DefaultClient.Do(req)