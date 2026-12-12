function nextJob(queue, cursor) {
  if (cursor >= queue.length) {
    return undefined;
  }
  queue.splice(0, 1);
  return queue[cursor];
}

module.exports = { nextJob };
