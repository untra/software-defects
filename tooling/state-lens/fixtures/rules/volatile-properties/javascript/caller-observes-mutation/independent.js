function topScore(scores) {
  scores.sort((a, b) => b - a);
  return scores[0];
}

function report(scores) {
  return `best ${topScore(scores)}`;
}

module.exports = { report };
