import { install } from "@sinonjs/fake-timers";

export const clock = install({ now: 0 });
