// STATEFUL TOOL: the ++ operator mutates i inside the test
let i = 0;
while (i++ < arr.length) {     // i is advanced even on the final test
  send(arr[i]);                // skips arr[0], reads arr[length] (undefined)
}

// RIGHT: separate the test from the mutation
for (let i = 0; i < arr.length; i++) send(arr[i]);