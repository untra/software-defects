function dropDone(queue: string[]): void {
  queue.pop();
}

function nextJob(queue: string[], cursor: number): string | undefined {
  if (cursor < queue.length) {
    dropDone(queue);
    return queue[cursor];
  }
  return undefined;
}

export { nextJob };
