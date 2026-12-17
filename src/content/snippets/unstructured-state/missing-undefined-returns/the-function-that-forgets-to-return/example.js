// BUG: the else path has no return -> undefined
function discount(user) {
  if (user.isMember) return 0.1;
  // forgot the non-member case
}
const price = base * (1 - discount(guest));   // NaN: 1 - undefined

// RIGHT: every path returns; lint with consistent-return
function discount(user) {
  return user.isMember ? 0.1 : 0;
}