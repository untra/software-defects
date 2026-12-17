char *p = malloc(16);
free(p);
strcpy(p, "oops");   /* use-after-free: undefined behavior */
free(p);             /* double-free: heap corruption */

/* RIGHT: null after free, single owner, check allocations */
free(p);
p = NULL;            /* now a stray use is a clean NULL deref */