package report

import (
	"fmt"
	"sort"
)

func Rank(scores []int) {
	sort.Ints(scores)
}

func Report(scores []int) string {
	Rank(scores)
	return fmt.Sprintf("lowest %d", scores[0])
}
