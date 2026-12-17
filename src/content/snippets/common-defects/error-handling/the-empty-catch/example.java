// SMELL: catch (Exception) hides bugs you never meant to catch
try {
    transfer(amount);
} catch (Exception e) {           // also catches NPEs and logic bugs
    log.info("retrying");         // and discards the stack trace
}

// RIGHT: catch the specific, recoverable exception; keep the cause
try {
    transfer(amount);
} catch (InsufficientFundsException e) {
    notifyUser(e);
}