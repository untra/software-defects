def next_job(queue, cursor):
    if cursor < len(queue):
        queue.sort()
        return queue[cursor]
    return None
