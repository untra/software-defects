function dropDone(queue) {
  queue.pop();
}

function nextJob(queue, cursor) {
  dropDone(queue);
  if (cursor < queue.length) {
    return queue[cursor];
  }
  return undefined;
}

module.exports = { nextJob };
