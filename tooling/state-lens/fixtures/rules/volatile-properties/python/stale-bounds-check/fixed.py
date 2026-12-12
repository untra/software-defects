def drop_done(queue):
    queue.pop()


def next_job(queue, cursor):
    drop_done(queue)
    if cursor < len(queue):
        return queue[cursor]
    return None
