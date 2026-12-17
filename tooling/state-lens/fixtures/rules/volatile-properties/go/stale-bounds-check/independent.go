package jobs

func NextJob(queue []string, cursor int) string {
	queue = queue[:len(queue)-1]
	return queue[cursor]
}
