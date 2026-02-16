use std::time::{SystemTime, UNIX_EPOCH};

fn get_time() -> u64 {
    let time = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("Time went backwards")
        .as_nanos() as u64;
    time
}

pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn create() -> Self {
        Self { state: get_time() }
    }

    fn generate(&mut self, inc: u64) -> u64 {
        let old_state = self.state;
        self.state = (old_state.wrapping_mul(182387124).wrapping_add(inc | 1)) ^ old_state;
        self.state
    }

    pub fn choose_random_binary_number(&mut self) -> u8 {
        let seed = get_time();
        let bit: u8 = (self.generate(seed) % 2) as u8;
        bit
    }
}
