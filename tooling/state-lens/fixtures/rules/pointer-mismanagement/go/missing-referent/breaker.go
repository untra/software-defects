package main
type User struct { Name string }
func f(users map[int]*User, id int) string {
	if u, ok := users[id]; ok { return u.Name }
	return ""
}
