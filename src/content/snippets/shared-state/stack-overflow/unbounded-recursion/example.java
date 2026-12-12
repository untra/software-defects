// SMELL: recursion deeper than the thread stack
int sum(int n) { return n == 0 ? 0 : n + sum(n - 1); }
sum(1_000_000);   // throws StackOverflowError

// RIGHT: iterate
int sum(int n) {
    int s = 0;
    for (; n > 0; n--) s += n;
    return s;
}