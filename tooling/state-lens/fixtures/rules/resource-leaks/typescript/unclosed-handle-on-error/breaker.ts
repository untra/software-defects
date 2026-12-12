import { open } from "node:fs/promises";
async function readConfig(path: string, other: { close(): Promise<void> }): Promise<unknown> {
  const file = await open(path, "r");
  try {
    return JSON.parse(await file.readFile("utf8"));
  } finally {
    await other.close();
  }
}
