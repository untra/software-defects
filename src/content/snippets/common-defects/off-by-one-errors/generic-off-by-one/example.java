// WRONG: <= walks one past the end -> exception
for (int i = 0; i <= arr.length; i++) process(arr[i]);

// RIGHT: use < not <=
for (int i = 0; i < arr.length; i++) process(arr[i]);