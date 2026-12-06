// SMELL: a mixin that mutates the target's state
const Timestamped = (obj) => Object.assign(obj, {
  touched: Date.now(),         // impure + shared mutation
});

// RIGHT: compose explicitly, keep data and behavior apart
const withTimestamp = (obj, now) => ({ ...obj, touched: now });