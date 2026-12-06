/* SMELL: recursion depth driven by attacker-shaped nested input.
   (stack-overflow x unconstrained-inputs) */
void parse(Node *n) {
    char scratch[4096];              /* a frame, per level of nesting */
    if (n->child) parse(n->child);   /* depth == nesting depth of input */
    use(scratch, n);
}
/* deeply nested input blows past the stack guard page -> smashes adjacent
   memory / crashes; in C this is memory corruption, not a clean exception. */

/* RIGHT: bound the depth at the boundary (and prefer iteration). */
void parse(Node *n, int depth) {
    if (depth > MAX_DEPTH) { reject(); return; }
    if (n->child) parse(n->child, depth + 1);
}