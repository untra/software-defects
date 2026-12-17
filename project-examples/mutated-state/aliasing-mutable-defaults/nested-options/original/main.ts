import { options } from "./options";

const first = options();
const second = options();
first.tags.push("tea");
console.log(second.tags.length);
