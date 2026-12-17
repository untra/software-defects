import { leader } from "./leaderboard";

const arrivals = ["mira", "ada", "lin"];
const first = leader(arrivals);
console.log(`leader ${first}, first arrival ${arrivals[0]}`);
