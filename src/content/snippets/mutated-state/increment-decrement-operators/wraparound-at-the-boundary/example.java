// SMELL: int silently overflows -- no exception
int max = Integer.MAX_VALUE;     // 2147483647
int oops = max + 1;              // -2147483648  (wrapped to MIN)

// the classic: a midpoint that goes negative on big arrays
int mid = (low + high) / 2;      // low+high can overflow

// RIGHT: fail loudly, or compute without overflowing
int safe = Math.addExact(max, 1);   // throws ArithmeticException
int m    = low + (high - low) / 2;  // never overflows