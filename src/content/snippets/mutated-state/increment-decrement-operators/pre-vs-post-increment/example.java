int i = 0;

// SMELL: post-increment returns the OLD value
int a = i++;        // a = 0, i = 1

// the classic self-assignment trap: i never advances
i = i++;            // i is STILL 0 (old value written back)

// RIGHT: ++i returns the new value; or just be explicit
int b = ++i;        // b = 2, i = 2
i += 1;             // unambiguous