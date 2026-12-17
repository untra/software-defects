package main

import (
	"fmt"
	"net/http/httptest"
)

func main() {
	recorder := httptest.NewRecorder()
	recorder.WriteString("ready")
	fmt.Println(recorder.Body.String())
}
