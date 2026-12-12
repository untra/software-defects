function resetSettings() {
  return { retries: 3, timeoutMs: 1000 };
}

function main() {
  let settings = { retries: 0, timeoutMs: 5000 };
  settings = resetSettings();
  console.log(`retries=${settings.retries} timeout=${settings.timeoutMs}`);
}

main();
