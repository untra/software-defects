const log = { on() {}, off() {} };
function handleRequest(id) {
  log.on("reload", () => id);
  return id;
}
