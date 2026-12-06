package main

import (
	"net/http/httptest"
	"testing"
)

func TestRecorder(t *testing.T) {
	recorder := httptest.NewRecorder()
	recorder.WriteString("ready")
	if recorder.Body.String() != "ready" {
		t.Fatal(recorder.Body.String())
	}
}
