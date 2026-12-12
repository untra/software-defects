/* SMELL: deep recursion smashes the fixed-size stack */
long sum(long n) { return n == 0 ? 0 : n + sum(n - 1); }
sum(10000000);   /* segfault: stack overflow, no exception */

/* RIGHT: a loop uses constant stack */
long sum(long n) {
    long s = 0;
    for (; n > 0; n--) s += n;
    return s;
}