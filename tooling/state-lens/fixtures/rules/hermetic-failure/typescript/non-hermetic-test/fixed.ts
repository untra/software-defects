import { test } from "node:test";
import assert from "node:assert";

type Environment = Readonly<Record<string, string | undefined>>;

export function endpoint(environment: Environment): string {
  const region = environment.DEPLOY_REGION ?? "us-east-1";
  return `https://${region}.api.example.invalid`;
}

test("endpoint defaults to us-east-1", () => {
  assert.equal(endpoint({}), "https://us-east-1.api.example.invalid");
});
