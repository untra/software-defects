def next_job(queue, cursor):
    if cursor >= len(queue):
        return None
    queue.pop(0)
    return queue[cursor]
