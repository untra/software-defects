import { open } from "node:fs/promises";
async function readConfig(path: string): Promise<unknown> {
  const file = await open(path, "r");
  const text = await file.readFile("utf8");
  const data = JSON.parse(text);
  await file.close();
  return data;
}
