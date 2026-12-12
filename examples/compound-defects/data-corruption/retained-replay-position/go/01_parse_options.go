package main

import (
	"fmt"
	"strings"
)

type run struct {
	positions map[string]int
	applied   map[string]int
	values    []string
}

func (r *run) parse(args []string) {
	positions := r.positions
	for _, arg := range args {
		name, value, _ := strings.Cut(arg, "=")
		r.apply(positions, name, value)
	}
}

func (r *run) apply(positions map[string]int, name, value string) {
	positions[name]++
	ordinal := positions[name]
	if ordinal > r.applied[name] {
		r.values = append(r.values, value)
		r.applied[name] = ordinal
	}
}

func main() {
	r := run{positions: make(map[string]int), applied: make(map[string]int)}
	r.parse([]string{"--tag=a", "--tag=b"})
	r.parse([]string{"--tag=a", "--tag=b", "--tag=c"})
	fmt.Println(strings.Join(r.values, ","))
}
