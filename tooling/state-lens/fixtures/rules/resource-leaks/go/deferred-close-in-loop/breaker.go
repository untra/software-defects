package main

import "os"

func count(paths []string) (int, error) {
	total := 0
	for _, p := range paths {
		f, err := os.Open(p)
		if err != nil {
			return total, err
		}
		alias := f
		defer alias.Close()
		total++
	}
	return total, nil
}
