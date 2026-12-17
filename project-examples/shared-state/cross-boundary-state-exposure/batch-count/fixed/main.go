package main

import (
    "fmt"
    "example.org/batches/batch"
)

func main() {
    fmt.Println(batch.Count(new(int), []string{"tea"}))
    fmt.Println(batch.Count(new(int), []string{"milk"}))
}
