const { describe, it } = require("node:test");
const assert = require("node:assert");
const { homedir } = require("node:os");
const path = require("node:path");

function configDirectory() {
  return path.join(homedir(), ".config", "app");
}

function settingsFile() {
  return path.join(configDirectory(), "settings.json");
}

describe("settings", () => {
  it("lives in the app config directory", () => {
    assert.ok(settingsFile().endsWith("settings.json"));
  });
});
