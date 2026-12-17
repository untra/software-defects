function dropFinished(queue) {
  queue.pop();
}

function jobAt(queue, cursor) {
  dropFinished(queue);
  if (cursor < queue.length) {
    return queue[cursor];
  }
  return "none";
}

module.exports = { jobAt };
