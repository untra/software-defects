const arr = [];
let i = 0;

// SMELL: post-increment indexes with the OLD value
arr[i++] = "a";     // writes index 0, then i = 1
arr[i++] = "b";     // writes index 1, then i = 2

// reading inline is where it bites
let n = 0;
console.log(n++ + " then " + n);   // "0 then 1"

// RIGHT: separate the bump from the use
arr.push("a", "b");