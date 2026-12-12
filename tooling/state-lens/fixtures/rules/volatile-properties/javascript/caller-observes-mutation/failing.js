function topScore(scores) {
  scores.sort((a, b) => b - a);
  return scores[0];
}

function report(scores) {
  const best = topScore(scores);
  return `best ${best}, first entry ${scores[0]}`;
}

module.exports = { report };
