import { status } from "./client.mjs";

const transport = async () => new Response("ready");
console.log(await status(transport));
