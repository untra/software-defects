// SMELL: the size multiply wraps, so the buffer is far too small.
// (increment/decrement operators x index out of bounds)
size_t n = count * width;          // count*width overflows size_t -> tiny n
char *buf = malloc(n);             // allocates the wrapped (small) size
for (size_t i = 0; i < count * width; i++)
    buf[i] = src[i];               // runs to the true length -> OOB write

// RIGHT: detect the overflow before allocating.
if (width != 0 && count > SIZE_MAX / width)
    return -1;                     // refuse the impossible size
char *buf = malloc(count * width);