// SMELL: an exception before close() leaks the stream
InputStream in = new FileInputStream(path);
parse(in);                 // throws -> close() never runs
in.close();

// RIGHT: try-with-resources closes on every exit path
try (InputStream in = new FileInputStream(path)) {
    parse(in);             // close() runs even if parse throws
}