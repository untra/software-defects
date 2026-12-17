// SMELL: the same timeout pasted, then one gets tweaked
setTimeout(retry, 30000);   // payments.ts
setTimeout(retry, 3000);    // billing.ts  -- typo? or intentional?

// RIGHT: one named constant, imported everywhere
export const RETRY_MS = 30_000;
setTimeout(retry, RETRY_MS);