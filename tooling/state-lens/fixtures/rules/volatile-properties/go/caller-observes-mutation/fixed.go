package report

import (
	"fmt"
	"slices"
	"sort"
)

func TopScore(scores []int) int {
	ordered := slices.Clone(scores)
	sort.Ints(ordered)
	return ordered[len(ordered)-1]
}

func Report(scores []int) string {
	best := TopScore(scores)
	return fmt.Sprintf("best %d, first entry %d", best, scores[0])
}
