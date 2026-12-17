class Cart {
  constructor() { this.items = []; }

  // SMELL: mutates this and returns nothing useful
  add(item) { this.items.push(item); }
}

// RIGHT: return a new cart, never mutate in place
const add = (cart, item) => ({ items: [...cart.items, item] });