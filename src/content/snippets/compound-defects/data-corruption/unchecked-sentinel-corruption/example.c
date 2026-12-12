// SMELL: an unchecked -1 'not found' return used as a write offset.
// (missing/undefined returns x file/network access)
long off = index_of(key);         // returns -1 when key is absent -- unchecked
pwrite(fd, rec, sizeof rec,
       off * sizeof rec);         // off == -1 -> writes before the file start,
                                  // corrupting the shared record

// RIGHT: check the sentinel before trusting it as an offset.
long off = index_of(key);
if (off < 0) return -1;           // absent -> append or error, never write blind
pwrite(fd, rec, sizeof rec, off * sizeof rec);