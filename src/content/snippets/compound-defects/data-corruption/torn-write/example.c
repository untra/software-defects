// SMELL: concurrent writers, unvalidated offset, no lock.
// (race conditions x lack of input validation)
char buf[256];
void write_at(int off, const char *s, int n) {
    memcpy(buf + off, s, n);      // off/n come from input, unchecked;
}                                 // concurrent calls overlap -> torn, OOB write

// RIGHT: validate the bounds, then serialize the writers with a lock.
void write_at(int off, const char *s, int n) {
    if (off < 0 || n < 0 || off + n > (int)sizeof buf) return;
    pthread_mutex_lock(&m);
    memcpy(buf + off, s, n);
    pthread_mutex_unlock(&m);
}