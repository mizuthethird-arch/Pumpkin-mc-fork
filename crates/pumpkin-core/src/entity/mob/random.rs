//! Random source for mob AI.
//!
//! Production draws every mob roll from the OS-seeded thread RNG. Tests can seed the
//! source for their own thread, so the same scenario makes the same rolls every run.

use rand::{RngExt, SeedableRng, rngs::StdRng};

#[cfg(test)]
use std::cell::RefCell;

#[cfg(test)]
thread_local! {
    static TEST_SOURCE: RefCell<Option<StdRng>> = const { RefCell::new(None) };
}

/// Returns the next generator for a mob roll.
pub fn next_mob_rng() -> StdRng {
    #[cfg(test)]
    {
        let seeded = TEST_SOURCE.with(|source| {
            source
                .borrow_mut()
                .as_mut()
                .map(|master| StdRng::seed_from_u64(master.random::<u64>()))
        });
        if let Some(rng) = seeded {
            return rng;
        }
    }
    StdRng::seed_from_u64(rand::rng().random::<u64>())
}

/// Makes every later mob roll on this thread repeat from `seed`.
#[cfg(test)]
pub fn seed_mob_random_for_tests(seed: u64) {
    TEST_SOURCE.with(|source| *source.borrow_mut() = Some(StdRng::seed_from_u64(seed)));
}

#[cfg(test)]
mod tests {
    use super::{next_mob_rng, seed_mob_random_for_tests};
    use rand::RngExt;

    #[test]
    fn a_seeded_mob_random_repeats_the_same_numbers() {
        seed_mob_random_for_tests(7);
        let first: Vec<u32> = (0..8).map(|_| next_mob_rng().random()).collect();
        seed_mob_random_for_tests(7);
        let second: Vec<u32> = (0..8).map(|_| next_mob_rng().random()).collect();
        assert_eq!(first, second);
    }
}
