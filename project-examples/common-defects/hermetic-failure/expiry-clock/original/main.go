package main

import (
	"example/expiry"
	"fmt"
	"time"
)

func main() {
	deadline := time.Unix(0, 0)
	fmt.Println(expiry.Expired(deadline), expiry.Expired(deadline))
}
