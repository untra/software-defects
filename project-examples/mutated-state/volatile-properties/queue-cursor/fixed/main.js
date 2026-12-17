const { jobAt } = require("./queue.js");

console.log(String(jobAt(["build", "test", "deploy"], 2)));
