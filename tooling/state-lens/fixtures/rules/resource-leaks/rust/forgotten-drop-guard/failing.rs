use std::cell::Cell;

struct Pool {
    available: Cell<u32>,
}

struct Connection<'a> {
    pool: &'a Pool,
}

impl Pool {
    fn checkout(&self) -> Option<Connection<'_>> {
        Some(Connection { pool: self })
    }
}

impl Drop for Connection<'_> {
    fn drop(&mut self) {
        self.pool.available.set(self.pool.available.get() + 1);
    }
}

fn handle_request(pool: &Pool) -> bool {
    match pool.checkout() {
        Some(conn) => {
            std::mem::forget(conn);
            true
        }
        None => false,
    }
}
