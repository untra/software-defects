// Errors are values you must thread through, not exceptions
func current(v, r float64) (float64, error) {
    if r == 0 {
        return 0, fmt.Errorf("resistance is zero")
    }
    return v / r, nil
}

i, err := current(5, 0)
if err != nil { return err }   // the compiler nags if you ignore it