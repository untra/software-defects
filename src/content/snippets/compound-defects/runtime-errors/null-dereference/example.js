// SMELL: a function that sometimes returns nothing, dereferenced anyway.
// (improper-initialization x missing/undefined returns)
function findUser(id) {
  for (const u of users) if (u.id === id) return u;
  // no match -> falls off the end -> returns undefined
}
const name = findUser(42).name;   // TypeError, but only for unknown ids

// RIGHT: make 'not found' explicit and handle it.
const user = findUser(42);
const name = user ? user.name : "(unknown)";