import { open } from "node:fs/promises";
async function openConfig(path) {
  const file = await open(path, "r");
  return file;
}
