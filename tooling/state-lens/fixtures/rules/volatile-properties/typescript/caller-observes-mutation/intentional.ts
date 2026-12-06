function rank(scores: number[]): void {
  scores.sort((a, b) => b - a);
}

function report(scores: number[]): string {
  rank(scores);
  return `first entry ${scores[0]}`;
}

export { report };
