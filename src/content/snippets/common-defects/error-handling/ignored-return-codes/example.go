// SMELL: the error is discarded with _
f, _ := os.Open(path)       // f may be nil
defer f.Close()             // nil pointer dereference

// RIGHT: check every error the moment it returns
f, err := os.Open(path)
if err != nil { return err }
defer f.Close()