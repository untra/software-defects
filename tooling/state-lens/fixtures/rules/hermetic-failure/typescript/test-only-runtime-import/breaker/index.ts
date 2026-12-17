import { type InstalledClock, install } from "@sinonjs/fake-timers";

export const clock: InstalledClock = install({ now: 0 });
