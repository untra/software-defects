// SMELL: double-checked locking without volatile.
// (improper initialization x threading & mutexes)
static Config inst;                       // not volatile
static Config get() {
    if (inst == null) {                   // 1st check, no lock
        synchronized (Config.class) {
            if (inst == null)
                inst = new Config();      // the ref can publish before the fields
        }
    }
    return inst;                          // another thread may see a half-built Config
}

// RIGHT: volatile makes the publication safe (or use a holder class / enum).
static volatile Config inst;
static Config get() {
    Config c = inst;
    if (c == null) {
        synchronized (Config.class) {
            c = inst;
            if (c == null) inst = c = new Config();
        }
    }
    return c;
}