/* SMELL: early return leaks the file and the buffer */
int load(const char *path) {
    FILE *f = fopen(path, "r");
    char *buf = malloc(N);
    if (read_header(f) < 0) return -1;   /* leaks f AND buf */
    /* ...use buf... */
    free(buf); fclose(f);
    return 0;
}

/* RIGHT: single cleanup path via goto */
int load(const char *path) {
    int rc = -1;
    FILE *f = fopen(path, "r");
    char *buf = malloc(N);
    if (read_header(f) < 0) goto out;
    rc = 0;
out:
    free(buf); if (f) fclose(f);   /* always runs */
    return rc;
}