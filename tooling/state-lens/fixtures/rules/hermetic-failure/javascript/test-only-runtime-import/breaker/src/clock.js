import { frozenClock } from "@acme/fakes/clock";

export const now = () => frozenClock().now();
