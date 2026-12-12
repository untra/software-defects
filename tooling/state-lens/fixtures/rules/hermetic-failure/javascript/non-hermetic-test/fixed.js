const test = require("node:test");
const assert = require("node:assert");

async function status(transport) {
  const response = await transport("https://status.example.invalid/health");
  return response.text();
}

test("status reports ready", async () => {
  const transport = async () => new Response("ready");
  assert.equal(await status(transport), "ready");
});
