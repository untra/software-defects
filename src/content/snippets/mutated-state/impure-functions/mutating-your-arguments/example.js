// SMELL: sort() mutates the array it is called on
function topThree(scores) {
  return scores.sort((a, b) => b - a).slice(0, 3);
}
const data = [3, 1, 2];
topThree(data);
data;          // [3, 2, 1]  <-- caller's array was reordered!

// RIGHT: copy before you transform
const topThree = (s) => [...s].sort((a, b) => b - a).slice(0, 3);