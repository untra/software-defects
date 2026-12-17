package main

type Door struct{}
func (Door) Close() {}

func leave(d Door) {
	d.Close()
}
