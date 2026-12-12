const sinon = require("sinon");
const { now } = require("../index.js");

sinon.useFakeTimers({ now: 0 });
console.log(now());
