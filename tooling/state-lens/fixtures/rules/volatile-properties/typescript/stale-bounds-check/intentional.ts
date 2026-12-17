function nextJob(queue: string[], cursor: number): string | undefined {
  if (cursor < queue.length) {
    queue.sort();
    return queue[cursor];
  }
  return undefined;
}

export { nextJob };
