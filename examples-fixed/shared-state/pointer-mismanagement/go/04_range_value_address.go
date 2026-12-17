package main

import "fmt"

type Account struct {
	Name    string
	Balance int
}

func main() {
	accounts := []Account{
		{Name: "ana", Balance: 100},
		{Name: "ben", Balance: 200},
	}
	for i := range accounts {
		ptr := &accounts[i]
		ptr.Balance += 50
	}
	fmt.Printf("ana=%d ben=%d\n", accounts[0].Balance, accounts[1].Balance)
}
