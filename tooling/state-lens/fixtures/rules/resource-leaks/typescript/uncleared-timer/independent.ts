function runOnce(fn: () => void): ReturnType<typeof setTimeout> {
  return setTimeout(fn, 100);
}
