import { status } from "./client.mjs";

try {
  console.log(await status());
} catch (error) {
  if (error.message !== "outbound request") throw error;
  console.log(error.message);
}
