class Ticker {
  mount() {
    this.timer = setInterval(() => {}, 100);
  }
  unmount() {
    clearInterval(this.otherTimer);
  }
}
