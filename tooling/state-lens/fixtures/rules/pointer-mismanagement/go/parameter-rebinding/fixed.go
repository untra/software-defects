package main
type Cfg struct { Port int }
func reset() *Cfg { return &Cfg{Port: 80} }
func f() int {
	c := &Cfg{Port: 90}
	c = reset()
	return c.Port
}
