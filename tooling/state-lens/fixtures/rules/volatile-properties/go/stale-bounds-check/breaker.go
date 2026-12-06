package jobs

func dropDone(queue *[]string) {
	*queue = (*queue)[:len(*queue)-1]
}

func NextJob(queue []string, cursor int) string {
	if cursor >= len(queue) {
		return ""
	}
	dropDone(&queue)
	return queue[cursor]
}
