/* SMELL: unsigned wraps; signed overflow is undefined behavior */
uint8_t x = 255;
x++;                       /* x == 0, not 256 */

/* CWE-680: an overflowed length feeds an allocation, then a copy */
uint16_t len = a + b;      /* a + b > 65535 wraps to something tiny */
char *buf = malloc(len);   /* too small */
memcpy(buf, src, a + b);   /* writes past the buffer */

/* RIGHT: check before you compute the size */
if (a > UINT16_MAX - b) return -1;   /* would overflow */
size_t n = (size_t)a + b;            /* widen, then allocate */