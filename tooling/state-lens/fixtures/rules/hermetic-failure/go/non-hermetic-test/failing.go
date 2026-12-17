package expiry

import (
	"testing"
	"time"
)

func Expired(deadline time.Time) bool {
	return !time.Now().Before(deadline)
}

func TestFutureDeadlineIsOpen(t *testing.T) {
	deadline := time.Date(2030, time.January, 1, 0, 0, 0, 0, time.UTC)
	if Expired(deadline) {
		t.Fatal("deadline expired early")
	}
}
