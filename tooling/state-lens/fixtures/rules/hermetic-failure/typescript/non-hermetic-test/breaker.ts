import { describe, expect, it } from "vitest";

function today(): Date {
  return new Date();
}

export function isWeekend(): boolean {
  const day = today().getDay();
  return day === 0 || day === 6;
}

describe("isWeekend", () => {
  it("returns false on a weekday", () => {
    expect(isWeekend()).toBe(false);
  });
});
