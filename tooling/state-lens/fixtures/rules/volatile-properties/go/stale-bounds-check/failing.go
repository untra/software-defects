package jobs

func NextJob(queue []string, cursor int) string {
	if cursor < len(queue) {
		queue = queue[:len(queue)-1]
		return queue[cursor]
	}
	return ""
}
