package report

import (
	"fmt"
	"sort"
)

func TopScore(scores []int) int {
	sort.Ints(scores)
	return scores[len(scores)-1]
}

func Report(scores []int) string {
	return fmt.Sprintf("best %d", TopScore(scores))
}
