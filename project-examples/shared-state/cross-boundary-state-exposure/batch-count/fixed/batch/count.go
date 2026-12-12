package batch

func Count(total *int, items []string) int {
    *total += len(items)
    return *total
}
