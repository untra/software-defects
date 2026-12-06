// SMELL: one shared SimpleDateFormat for every thread
static final SimpleDateFormat FMT = new SimpleDateFormat("yyyy-MM-dd");
String render(Date d) { return FMT.format(d); }   // FMT keeps a mutable
                                                  // Calendar -> threads read
                                                  // each other's half-write

// RIGHT: give each call its own formatter (no shared state)
String render(Date d) {
    return new SimpleDateFormat("yyyy-MM-dd").format(d);
}