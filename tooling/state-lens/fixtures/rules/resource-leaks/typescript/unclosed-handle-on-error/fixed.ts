import { open } from "node:fs/promises";
async function readConfig(path: string): Promise<unknown> {
  const file = await open(path, "r");
  const handle = file as unknown as { close(): Promise<void> };
  try {
    return JSON.parse(await file.readFile("utf8"));
  } finally {
    await handle.close();
  }
}
