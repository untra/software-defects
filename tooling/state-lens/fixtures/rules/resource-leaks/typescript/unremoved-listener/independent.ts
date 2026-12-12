interface Sink { on(event: string, fn: () => void): void; }
function register(sink: Sink): void {
  sink.on("reload", () => {});
}
