function nextJob(queue, cursor) {
  queue.pop();
  return queue[cursor];
}

module.exports = { nextJob };
