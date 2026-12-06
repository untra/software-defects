def drop_done(queue):
    queue.pop()


def next_job(queue, cursor):
    if cursor < len(queue):
        drop_done(queue)
        return queue[cursor]
    return None
