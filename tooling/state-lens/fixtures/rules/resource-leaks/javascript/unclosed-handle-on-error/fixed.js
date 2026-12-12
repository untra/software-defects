import { open } from "node:fs/promises";
async function readConfig(path) {
  const file = await open(path, "r");
  try {
    return JSON.parse(await file.readFile("utf8"));
  } finally {
    await file.close();
  }
}
