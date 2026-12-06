/* SMELL: a freed pointer is still aliased and read.
   (aliasing-mutable-defaults x pointer-mismanagement) */
char *p = malloc(32);
strcpy(p, "session");
char *alias = p;          /* a second name for the same allocation */
free(p);                  /* the slot can now be handed to anyone */
puts(alias);              /* use-after-free: prints whatever reused it */

/* RIGHT: drop every alias at free; null it so a stale read is caught. */
free(p);
p = alias = NULL;         /* no live name points at freed memory */