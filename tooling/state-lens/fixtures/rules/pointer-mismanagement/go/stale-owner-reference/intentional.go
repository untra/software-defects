package main
type Item struct { V int }
func f() {
	s := make([]Item, 1, 1)
	p := &s[0]
	p.V = 9
	s = append(s, Item{V: 2})
}
