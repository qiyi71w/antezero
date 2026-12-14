//! Indexed resets, the ones training takes, play training seeds only:
//! bucket split v1 holds out the seeds whose SHA-256 starts below 0x10.

use std::sync::Arc;

use sim::balatro::{BalConfig, BalEnv, is_training_seed, load_starts, seed_from_index};

/// Indices from both ends of the range, enough for about 256 whose first
/// seed `RLBalatro` derives is held out.
fn indices() -> impl Iterator<Item = u64> {
	(0..4096).chain(u64::MAX - 63..=u64::MAX)
}

#[test]
fn the_split_holds_out_the_seeds_whose_hash_starts_below_0x10() {
	// The first bytes of their SHA-256: 0x00, 0x05, 0x0f.
	for seed in ["NI1DK5ZI", "SQI3FE9I", "AAAA1114"] {
		assert!(!is_training_seed(seed), "{seed} is held out");
	}
	// 0x10, 0x16, 0xee, 0x5e (the UTF-8 bytes of a non-ASCII seed).
	for seed in ["AAAA116Y", "Q6BDLRX1", "11111111", "种子"] {
		assert!(is_training_seed(seed), "{seed} is a training seed");
	}
}

#[test]
fn an_indexed_new_run_plays_a_training_seed() {
	let mut env = BalEnv::try_new(BalConfig::default()).expect("the default options are valid");
	for i in indices() {
		env.reset_index(i);
		let seed = env.game().rng.seed();
		assert!(
			is_training_seed(seed),
			"index {i} plays the held-out seed {seed}"
		);
		assert_eq!(seed, seed_from_index(i), "index {i}");
		assert_eq!(seed.len(), 8, "index {i}");
	}
}

#[test]
fn an_indexed_reset_reseeds_a_start_point_with_a_training_seed() {
	let point = load_starts("seed START deck b_red stake 8\n", &[0])
		.expect("a new run replays")
		.pop()
		.expect("the start point of the new run");
	let mut env = BalEnv::try_new(BalConfig::default()).expect("the default options are valid");
	env.set_start(Some(Arc::new(point)), true);
	for i in indices() {
		env.reset_index(i);
		let seed = env.game().rng.seed();
		assert!(
			is_training_seed(seed),
			"index {i} reseeds with the held-out seed {seed}"
		);
		assert_eq!(seed, seed_from_index(i), "index {i}");
	}
}
