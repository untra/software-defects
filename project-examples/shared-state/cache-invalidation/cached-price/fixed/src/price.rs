#[derive(Default)]
pub struct Price {
    amount: u32,
    cached: Option<u32>,
}

impl Price {
    pub fn set(&mut self, amount: u32) {
        self.amount = amount;
        self.cached = None;
    }

    pub fn total(&mut self) -> u32 {
        *self.cached.get_or_insert(self.amount)
    }
}
