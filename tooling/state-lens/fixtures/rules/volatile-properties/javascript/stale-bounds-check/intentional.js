function nextJob(queue, cursor) {
  if (cursor < queue.length) {
    queue.sort();
    return queue[cursor];
  }
  return undefined;
}

module.exports = { nextJob };
