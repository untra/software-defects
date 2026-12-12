// SMELL: check-then-act across threads
if (instance == null) {        // thread A and B both see null
    instance = new Service();  // two instances created
}

// RIGHT: atomic or properly synchronized init
private static final AtomicReference<Service> ref = new AtomicReference<>();
ref.compareAndSet(null, new Service());