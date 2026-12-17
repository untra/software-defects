import { EventEmitter } from "node:events";
const bus = new EventEmitter();
function subscribeReload(cb) {
  bus.on("reload", cb);
  return () => bus.off("reload", cb);
}
