const sinon = require("sinon");
const { timeout } = require("../index.js");

sinon.useFakeTimers();
console.log(timeout());
