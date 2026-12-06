package main

import (
	"fmt"

	"example/internal/fakes"
)

func main() {
	fmt.Println(fakes.NewClock().Now)
}
