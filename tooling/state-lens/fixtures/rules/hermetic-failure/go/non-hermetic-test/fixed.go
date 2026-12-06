package expiry

import (
	"testing"
	"time"
)

func Expired(deadline, now time.Time) bool {
	return !now.Before(deadline)
}

func TestFutureDeadlineIsOpen(t *testing.T) {
	deadline := time.Date(2030, time.January, 1, 0, 0, 0, 0, time.UTC)
	if Expired(deadline, deadline.Add(-time.Hour)) {
		t.Fatal("deadline expired early")
	}
}
