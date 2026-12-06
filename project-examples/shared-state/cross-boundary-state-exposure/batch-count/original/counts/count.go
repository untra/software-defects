package counts

var total int

func Count(items []string) int {
    total += len(items)
    return total
}
