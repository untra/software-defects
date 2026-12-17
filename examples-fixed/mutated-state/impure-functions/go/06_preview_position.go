package main

import "fmt"

func preview(position int) int { return position + 1 }
func main() {
	const name = "tag"
	positions := make(map[string]int)
	first := preview(positions[name])
	second := preview(positions[name])
	fmt.Println(first, second, positions[name])
	positions[name] = second
	fmt.Println("consumed", positions[name])
}
