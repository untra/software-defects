// SMELL: lock order depends on argument order -> deadlock
void transfer(Account a, Account b, long amt) {
    synchronized (a) { synchronized (b) { /* ... */ } }
}

// RIGHT: order locks by a stable key (e.g. account id)
void transfer(Account a, Account b, long amt) {
    Account first = a.id < b.id ? a : b, second = a.id < b.id ? b : a;
    synchronized (first) { synchronized (second) { /* ... */ } }
}