package main

import (
    "fmt"
    "example.org/batches/counts"
)

func main() {
    fmt.Println(counts.Count([]string{"tea"}))
    fmt.Println(counts.Count([]string{"milk"}))
}
