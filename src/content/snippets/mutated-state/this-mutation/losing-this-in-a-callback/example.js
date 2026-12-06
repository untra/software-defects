class Timer {
  constructor() { this.count = 0; }
  tick() { this.count++; }      // depends on `this`
}
const t = new Timer();

// SMELL: passing the method drops its receiver
setInterval(t.tick, 1000);      // TypeError: this is undefined

// RIGHT: bind the receiver, or wrap in an arrow
setInterval(() => t.tick(), 1000);