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
