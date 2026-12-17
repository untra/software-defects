// SMELL: one shared instance with mutable state, used by every thread.
// (this mutation x cross-boundary state exposure)
static final SimpleDateFormat FMT = new SimpleDateFormat("yyyy-MM-dd");
String format(Date d) { return FMT.format(d); }   // mutates FMT's internal
                                                  // calendar fields on `this`

// two requests interleave inside format() -> one sees the other's date,
// or a garbled string. Never fails under a single-threaded test.

// RIGHT: don't share mutable state; use an immutable, thread-safe type.
String format(Date d) {
    return DateTimeFormatter.ISO_DATE.format(
        d.toInstant().atZone(ZoneOffset.UTC).toLocalDate());   // no `this` to corrupt
}