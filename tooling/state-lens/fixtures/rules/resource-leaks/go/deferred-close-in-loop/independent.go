package main

type Closer struct{}
func (Closer) Close() {}

func work(n int) {
	for i := 0; i < n; i++ {
		c := Closer{}
		c.Close()
	}
}
