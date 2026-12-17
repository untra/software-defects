package main
type E struct { ID int }
type Ring struct { slots [2]E; next int }
func (r *Ring) Push(e E) *E { s := &r.slots[r.next%2]; *s = e; r.next++; cp := *s; return &cp }
func f() int {
	var ring Ring
	a := ring.Push(E{ID: 1})
	ring.Push(E{ID: 2})
	return a.ID
}
