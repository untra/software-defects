function topScore(scores: number[]): number {
  const ordered = [...scores].sort((a, b) => b - a);
  return ordered[0];
}

function report(scores: number[]): string {
  const best = topScore(scores);
  return `best ${best}, first entry ${scores[0]}`;
}

export { report };
