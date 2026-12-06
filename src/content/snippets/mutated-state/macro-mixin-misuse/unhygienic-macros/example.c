/* SMELL: function-like macro with unguarded args */
#define SQUARE(x) x * x
SQUARE(1 + 2)        /* expands to 1 + 2 * 1 + 2 = 5, not 9 */

/* SMELL: argument evaluated twice */
#define MAX(a, b) ((a) > (b) ? (a) : (b))
MAX(i++, j++)        /* increments the winner twice */

/* RIGHT: a real (inline) function -- typed, one evaluation */
static inline int square(int x) { return x * x; }