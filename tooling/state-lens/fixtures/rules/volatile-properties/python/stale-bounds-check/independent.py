def next_job(queue, cursor):
    queue.pop()
    return queue[cursor]
