class Ticker {
  timer?: ReturnType<typeof setInterval>;
  other?: ReturnType<typeof setInterval>;
  mount(): void {
    this.timer = setInterval(() => {}, 100);
  }
  unmount(): void {
    clearInterval(this.other);
  }
}
