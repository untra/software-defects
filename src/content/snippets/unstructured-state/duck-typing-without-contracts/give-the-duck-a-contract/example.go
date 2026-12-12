// An interface is a contract the compiler enforces structurally.
type Saver interface { Save() error }

func persist(s Saver) error {
    return s.Save()        // anything passed MUST implement Save()
}

// Passing a type without Save() simply won't compile.