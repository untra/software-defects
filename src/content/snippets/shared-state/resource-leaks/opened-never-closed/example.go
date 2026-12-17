// SMELL: response body is a file descriptor -- never closed
resp, _ := http.Get(url)
body, _ := io.ReadAll(resp.Body)   // resp.Body leaks every call
// thousands of requests -> "too many open files"

// RIGHT: defer Close right after the error check
resp, err := http.Get(url)
if err != nil { return err }
defer resp.Body.Close()            // released when the function returns
body, _ := io.ReadAll(resp.Body)