import { open } from "node:fs/promises";
async function openConfig(path: string) {
  const file = await open(path, "r");
  return file;
}
