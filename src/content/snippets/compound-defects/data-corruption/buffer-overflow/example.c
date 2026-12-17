/* SMELL: unchecked length writes past the buffer into adjacent memory.
   (pointer-mismanagement x index-out-of-bounds) */
char name[16];
strcpy(name, input);     /* input over 15 chars -> overwrites the stack */

/* RIGHT: bound the write to the buffer you actually own. */
char name[16];
snprintf(name, sizeof name, "%s", input);   /* truncates, never overflows */