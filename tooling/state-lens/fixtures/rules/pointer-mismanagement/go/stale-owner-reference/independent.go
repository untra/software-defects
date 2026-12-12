package main
type Item struct { V int }
func f() {
	s := make([]Item, 1, 1)
	other := make([]Item, 1, 1)
	p := &s[0]
	other = append(other, Item{V: 2})
	p.V = 9
	_ = other
}
