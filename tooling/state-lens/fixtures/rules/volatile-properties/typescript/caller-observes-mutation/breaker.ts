const order = (entries: string[]): void => {
  entries.reverse();
};

function newest(entries: string[]): string {
  order(entries);
  return entries[0];
}

function summary(log: string[]): string {
  const latest = newest(log);
  return `${latest} of ${log.length}, oldest ${log[0]}`;
}

export { summary };
