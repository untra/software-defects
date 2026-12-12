function dropDone(queue: string[]): void {
  queue.pop();
}

function nextJob(queue: string[], cursor: number): string | undefined {
  dropDone(queue);
  if (cursor < queue.length) {
    return queue[cursor];
  }
  return undefined;
}

export { nextJob };
