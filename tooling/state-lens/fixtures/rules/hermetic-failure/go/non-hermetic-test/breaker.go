package session

import (
	"testing"
	clock "time"
)

func now() clock.Time {
	return clock.Now()
}

func Fresh(issued clock.Time) bool {
	return now().Sub(issued) < clock.Hour
}

func TestRecentSessionIsFresh(t *testing.T) {
	issued := clock.Date(2024, clock.June, 1, 12, 0, 0, 0, clock.UTC)
	if !Fresh(issued) {
		t.Fatal("session expired")
	}
}
