const test = require("node:test");
const assert = require("node:assert");

async function status() {
  const response = await fetch("https://status.example.invalid/health");
  return response.text();
}

test("status reports ready", async () => {
  assert.equal(await status(), "ready");
});
