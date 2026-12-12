function startPoller(fn: () => void): ReturnType<typeof setInterval> {
  return setInterval(fn, 100);
}
