// SMELL: a signed delta cast to unsigned before joining a shared counter.
// (type errors x resource contention)
int delta = price_after - price_before;   // can be negative
shared_total += (size_t)delta;            // -5 -> ~1.8e19; the total is garbage
// many writers contend on shared_total; one negative delta poisons it for all.

// RIGHT: keep signedness consistent end to end; aggregate as signed.
long long delta = price_after - price_before;
shared_total += delta;                    // negatives subtract correctly