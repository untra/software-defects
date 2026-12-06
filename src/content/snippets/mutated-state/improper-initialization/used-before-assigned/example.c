// SMELL: local is never initialized -- reads indeterminate memory
int total() {
    int sum;                 // garbage value
    for (int i = 0; i < 10; i++)
        sum += i;            // adds to garbage; result is nonsense
    return sum;
}

// RIGHT: initialize at the point of declaration
int total() {
    int sum = 0;             // a defined starting state
    for (int i = 0; i < 10; i++)
        sum += i;
    return sum;
}