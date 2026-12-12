package main
type User struct { Name string }
func f(users map[int]*User, id int) string {
	u := users[id]
	if u == nil { return "" }
	return u.Name
}
