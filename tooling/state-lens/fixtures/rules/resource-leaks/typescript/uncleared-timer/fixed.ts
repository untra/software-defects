class Ticker {
  timer?: ReturnType<typeof setInterval>;
  mount(): void {
    this.timer = setInterval(() => {}, 100);
  }
  unmount(): void {
    clearInterval(this.timer as ReturnType<typeof setInterval>);
  }
}
