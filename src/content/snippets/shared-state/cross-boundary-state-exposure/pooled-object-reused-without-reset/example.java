// SMELL: a ThreadLocal left set when the thread returns to the pool
static final ThreadLocal<User> CURRENT = new ThreadLocal<>();
void handle(Req r) {
    CURRENT.set(r.user());
    process();                   // pooled thread reused -> CURRENT still set
}                                // for the *next* request on this thread

// RIGHT: clear the ThreadLocal in a finally, before the thread is recycled
void handle(Req r) {
    CURRENT.set(r.user());
    try { process(); }
    finally { CURRENT.remove(); }
}