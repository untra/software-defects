// SMELL: a field mutated to a different type than the next line assumes.
// (this mutation x type errors)
class Cart {
  constructor() { this.total = 0; }         // number
  applyCoupon(code) { this.total = code; }  // oops: now a string
}
const c = new Cart();
c.applyCoupon("SAVE10");
c.total.toFixed(2);   // TypeError: c.total.toFixed is not a function

// RIGHT: keep the field's type stable; parse input into the right shape.
applyCoupon(code) { this.discount = lookup(code); }  // total stays a number