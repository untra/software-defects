package main

import "fmt"

func preview(positions map[string]int, name string) int {
	positions[name]++
	return positions[name]
}
func main() {
	const name = "tag"
	positions := make(map[string]int)
	first := preview(positions, name)
	second := preview(positions, name)
	fmt.Println(first, second, positions[name])
}
