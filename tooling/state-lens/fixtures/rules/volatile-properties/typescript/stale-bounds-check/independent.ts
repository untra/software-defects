function nextJob(queue: string[], cursor: number): string | undefined {
  queue.pop();
  return queue[cursor];
}

export { nextJob };
