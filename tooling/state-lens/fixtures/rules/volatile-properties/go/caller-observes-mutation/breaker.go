package report

import (
	"fmt"
	order "sort"
)

func arrange(entries []string) {
	order.Strings(entries)
}

func First(entries []string) string {
	arrange(entries)
	return entries[0]
}

func Summary(log []string) string {
	first := First(log)
	return fmt.Sprintf("%s, latest %s", first, log[len(log)-1])
}
