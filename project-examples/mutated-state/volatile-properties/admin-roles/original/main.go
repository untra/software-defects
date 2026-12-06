package main

import (
	"example/auth"
	"fmt"
)

func main() {
	role := auth.UpdateProfile("editor")
	fmt.Println("editor can delete:", auth.CanDelete(role))
}
