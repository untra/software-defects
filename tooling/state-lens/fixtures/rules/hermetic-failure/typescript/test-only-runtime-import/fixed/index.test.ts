import { install } from "@sinonjs/fake-timers";
import { now } from "./index";

install({ now: 0 });
console.log(now());
