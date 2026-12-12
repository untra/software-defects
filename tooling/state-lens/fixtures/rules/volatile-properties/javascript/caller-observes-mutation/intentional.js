function rank(scores) {
  scores.sort((a, b) => b - a);
}

function report(scores) {
  rank(scores);
  return `first entry ${scores[0]}`;
}

module.exports = { report };
