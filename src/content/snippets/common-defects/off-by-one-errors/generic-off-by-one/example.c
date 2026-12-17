/* WRONG: <= reads one past the array -- undefined behavior */
for (int i = 0; i <= 5; i++) process(arr[i]);   /* arr[5] is garbage */

/* RIGHT */
for (int i = 0; i < 5; i++) process(arr[i]);