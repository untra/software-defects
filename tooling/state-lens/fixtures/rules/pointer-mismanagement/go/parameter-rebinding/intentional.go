package main
type Cfg struct { Port int }
func reset(c *Cfg) { c.Port = 80 }
func f() int {
	c := &Cfg{Port: 90}
	reset(c)
	return c.Port
}
