package main
type Cfg struct { Port int }
func reset(c *Cfg) { c = &Cfg{Port: 80}; _ = c }
func f() int {
	c := &Cfg{Port: 90}
	reset(c)
	c = &Cfg{Port: 80}
	return c.Port
}
