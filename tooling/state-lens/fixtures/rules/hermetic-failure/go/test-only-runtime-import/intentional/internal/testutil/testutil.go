package testutil

import "testing"

func Directory(tb testing.TB) string {
	tb.Helper()
	return tb.TempDir()
}
