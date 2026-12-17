package main
type User struct { Name string }
func f(users map[int]*User, id int) string { return users[id].Name }
