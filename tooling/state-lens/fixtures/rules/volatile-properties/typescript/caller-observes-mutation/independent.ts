function topScore(scores: number[]): number {
  scores.sort((a, b) => b - a);
  return scores[0];
}

function report(scores: number[]): string {
  return `best ${topScore(scores)}`;
}

export { report };
