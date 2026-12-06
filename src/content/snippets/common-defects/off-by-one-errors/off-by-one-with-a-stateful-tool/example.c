/* STATEFUL TOOL: a mutated pointer walks one element too far */
int *p = arr;
for (int i = 0; i <= 5; i++) {   /* <= and *p++ both overshoot */
    printf("%d ", *p++);          /* reads arr[5]: past the array */
}

/* RIGHT: stop before the end */
for (int i = 0; i < 5; i++) printf("%d ", arr[i]);