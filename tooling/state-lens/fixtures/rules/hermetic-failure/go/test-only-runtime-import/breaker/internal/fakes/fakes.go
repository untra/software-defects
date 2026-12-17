package fakes

import "testing"

type Clock struct {
	Now int64
}

func NewClock() *Clock {
	return &Clock{}
}

func Advance(tb testing.TB, clock *Clock, by int64) {
	tb.Helper()
	clock.Now += by
}
