package main

import (
	"fmt"
	"strings"
)

func main() {
	var body strings.Builder
	body.WriteString("ready")
	fmt.Println(body.String())
}
