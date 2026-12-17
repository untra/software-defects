package main

import (
	"testing"

	"example/internal/testutil"
)

func TestDirectory(t *testing.T) {
	if testutil.Directory(t) == "" {
		t.Fatal("no directory")
	}
}
