// LIVELOCK: both threads politely back off forever
while (!acquireBoth()) {
    releaseAll();
    Thread.sleep(0);     // both retry in lockstep, get nowhere
}

// RIGHT: randomized backoff breaks the symmetry
while (!acquireBoth()) {
    releaseAll();
    Thread.sleep(random.nextInt(50));   // jitter
}