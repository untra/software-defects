use std::cell::Cell;

struct Pool {
    available: Cell<u32>,
}

struct Connection<'a> {
    pool: &'a Pool,
}

impl Drop for Connection<'_> {
    fn drop(&mut self) {
        self.pool.available.set(self.pool.available.get() + 1);
    }
}

fn handle_request(pool: &Pool) {
    let conn = Connection { pool };
    let moved = conn;
    std::mem::forget(moved);
}
