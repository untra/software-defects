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
	best := TopScore(scores)
	return fmt.Sprintf("best %d, first entry %d", best, scores[0])
}
