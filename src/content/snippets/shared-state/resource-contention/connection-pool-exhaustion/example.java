// SMELL: close() skipped on the exception path
Connection c = pool.getConnection();
Result r = c.query(sql);   // throws -> c is never closed
c.close();

// RIGHT: try-with-resources closes c no matter what
try (Connection c = pool.getConnection()) {
    return c.query(sql);
}