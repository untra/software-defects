int i = 0;
int a[4];

/* UNDEFINED BEHAVIOR: i read & written with no sequence point */
a[i] = i++;          /* which index? the standard does not say */
int x = i++ + ++i;   /* result is not portable -- anything goes */

/* RIGHT: one mutation per statement, ordered explicitly */
a[i] = 0;
i++;