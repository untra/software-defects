package main

import "os"

func openSingle(p string) (*os.File, error) {
	return os.Open(p)
}
