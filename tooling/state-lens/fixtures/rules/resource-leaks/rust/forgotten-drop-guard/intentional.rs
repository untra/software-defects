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

fn acquire(pool: &Pool) -> Connection<'_> {
    Connection { pool }
}
