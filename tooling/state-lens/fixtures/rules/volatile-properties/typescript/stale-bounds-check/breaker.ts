function nextJob(queue: string[], cursor: number): string | undefined {
  if (cursor >= queue.length) {
    return undefined;
  }
  queue.splice(0, 1);
  return queue[cursor];
}

export { nextJob };
