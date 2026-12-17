function dropFinished(queue) {
  queue.pop();
}

function jobAt(queue, cursor) {
  if (cursor < queue.length) {
    dropFinished(queue);
    return queue[cursor];
  }
  return "none";
}

module.exports = { jobAt };
