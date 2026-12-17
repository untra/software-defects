import { test } from "node:test";
import assert from "node:assert";

export function endpoint(): string {
  const region = process.env.DEPLOY_REGION ?? "us-east-1";
  return `https://${region}.api.example.invalid`;
}

test("endpoint defaults to us-east-1", () => {
  assert.equal(endpoint(), "https://us-east-1.api.example.invalid");
});
