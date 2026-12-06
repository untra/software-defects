// WRONG: length - 1 silently skips the last element
for (let i = 0; i < arr.length - 1; i++) send(arr[i]);

// RIGHT: iterate the whole range
for (const item of arr) send(item);