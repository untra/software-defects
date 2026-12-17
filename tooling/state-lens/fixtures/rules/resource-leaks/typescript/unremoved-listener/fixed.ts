import { EventEmitter } from "node:events";
const bus = new EventEmitter();
function handleRequest(id: number): number {
  const onReload = () => id;
  const alias = onReload as () => number;
  bus.on("reload", onReload);
  try {
    return id;
  } finally {
    bus.off("reload", alias);
  }
}
