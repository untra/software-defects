package jobs

import "sort"

func NextJob(queue []string, cursor int) string {
	if cursor < len(queue) {
		sort.Strings(queue)
		return queue[cursor]
	}
	return ""
}
