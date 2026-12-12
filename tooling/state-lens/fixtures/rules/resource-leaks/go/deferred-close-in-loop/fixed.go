package main

import "os"

func countOne(p string) error {
	f, err := os.Open(p)
	if err != nil {
		return err
	}
	defer f.Close()
	return nil
}

func count(paths []string) (int, error) {
	total := 0
	for _, p := range paths {
		if err := countOne(p); err != nil {
			return total, err
		}
		total++
	}
	return total, nil
}
