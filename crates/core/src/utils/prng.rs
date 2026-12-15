// xoshiro256++ 1.0 paired with a SplitMix64 initialiser
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct PRNG {
    s: [u64; 4],
}

impl PRNG {
    pub const fn new(mut seed: u64) -> Self {
        let mut s = [0u64; 4];
        let mut i = 0;
        // Splitmix64 state generator
        while i < 4 {
            seed = seed.wrapping_add(0x9E3779B97F4A7C15);
            let mut z = seed;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
            s[i] = z ^ (z >> 31);
            i += 1;
        }
        Self { s }
    }

    pub const fn random_u64(&mut self) -> u64 {
        let res = self.s[0]
            .wrapping_add(self.s[3])
            .rotate_left(23)
            .wrapping_add(self.s[0]);
        let t = self.s[1] << 17;

        self.s[2] ^= self.s[0];
        self.s[3] ^= self.s[1];
        self.s[1] ^= self.s[2];
        self.s[0] ^= self.s[3];

        self.s[2] ^= t;
        self.s[3] = self.s[3].rotate_left(45);
        res
    }

    pub const fn random_sparse_u64(&mut self) -> u64 {
        self.random_u64() & self.random_u64() & self.random_u64()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prng_is_deterministic() {
        let mut rng1 = PRNG::new(0x1234_5678_9ABC_DEF0);
        let mut rng2 = PRNG::new(0x1234_5678_9ABC_DEF0);

        for _ in 0..100 {
            assert_eq!(rng1.random_u64(), rng2.random_u64());
        }
    }

    #[test]
    fn prng_different_seeds_and_non_zero_from_zero_seed() {
        // Seed 0 must still produce non-zero state thanks to SplitMix64
        let mut zero_seeded = PRNG::new(0);
        let a = zero_seeded.random_u64();
        let b = zero_seeded.random_u64();
        assert_ne!(a, 0);
        assert_ne!(a, b);

        let mut other = PRNG::new(1);
        assert_ne!(a, other.random_u64());
    }
}
