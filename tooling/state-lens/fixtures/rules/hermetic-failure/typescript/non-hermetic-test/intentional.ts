import { afterEach, expect, test, vi } from "vitest";

export function endpoint(): string {
  const region = process.env.DEPLOY_REGION ?? "us-east-1";
  return `https://${region}.api.example.invalid`;
}

afterEach(() => {
  vi.unstubAllEnvs();
});

test("endpoint uses the region the test stubs", () => {
  vi.stubEnv("DEPLOY_REGION", "eu-west-1");
  expect(endpoint()).toBe("https://eu-west-1.api.example.invalid");
});
