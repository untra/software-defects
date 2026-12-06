package jobs

func NextJob(queue []string, cursor int) string {
	queue = queue[:len(queue)-1]
	if cursor < len(queue) {
		return queue[cursor]
	}
	return ""
}
