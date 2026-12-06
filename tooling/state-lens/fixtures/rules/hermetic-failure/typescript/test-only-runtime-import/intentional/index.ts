import type { InstalledClock } from "@sinonjs/fake-timers";

export function advance(clock: InstalledClock, milliseconds: number): void {
  clock.tick(milliseconds);
}
