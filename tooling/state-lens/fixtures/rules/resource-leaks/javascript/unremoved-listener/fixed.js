import { EventEmitter } from "node:events";
const bus = new EventEmitter();
function handleRequest(id) {
  const onReload = () => id;
  bus.on("reload", onReload);
  try {
    return id;
  } finally {
    bus.off("reload", onReload);
  }
}
