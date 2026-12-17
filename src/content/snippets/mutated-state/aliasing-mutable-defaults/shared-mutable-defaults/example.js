// SMELL: one object literal shared as a default by every caller
const SHARED = {};
function tag(item, into = SHARED) {   // default is the SAME object each call
  into[item] = true;
  return into;
}
tag("a"); tag("b");   // { a: true, b: true } -- leaked across calls

// RIGHT: build a fresh container when none is passed
function tag(item, into) {
  into = into ?? {};
  into[item] = true;
  return into;
}