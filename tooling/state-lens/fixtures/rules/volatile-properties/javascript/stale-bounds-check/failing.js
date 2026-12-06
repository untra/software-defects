function dropDone(queue) {
  queue.pop();
}

function nextJob(queue, cursor) {
  if (cursor < queue.length) {
    dropDone(queue);
    return queue[cursor];
  }
  return undefined;
}

module.exports = { nextJob };
