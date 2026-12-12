package main
type Cfg struct { Port int }
func reset(c *Cfg) { c = &Cfg{Port: 80}; _ = c }
func f() int {
	c := &Cfg{Port: 90}
	other := &Cfg{Port: 10}
	reset(other)
	return c.Port
}
