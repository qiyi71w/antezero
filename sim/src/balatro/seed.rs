//! The seeds of the new runs that a seed index starts: training seeds only.
//!
//! Seeds split into two buckets (split v1) by the SHA-256 of their UTF-8
//! bytes: a first byte below `0x10` (about 1/16 of all seeds) is held out
//! for evaluation, the rest are training seeds. An indexed reset, the one
//! training uses, starts a new run or reseeds a start point with a training
//! seed. A start point that is not reseeded keeps its recording's seed, and
//! a seed given as a string is played as is.

use sha2::{Digest, Sha256};

use crate::{SEED_CHARS, num};

/// Whether `seed` is a training seed of bucket split v1: the first byte of
/// the SHA-256 of its UTF-8 bytes is `0x10` or more.
#[must_use]
pub fn is_training_seed(seed: &str) -> bool {
	Sha256::digest(seed.as_bytes())[0] >= 0x10
}

/// The seed of the new run that seed index `i` starts: eight seed
/// characters, always a training seed (see [`is_training_seed`]).
///
/// `RLBalatro`'s derivation turns `i` into a stream of seed characters and
/// takes its first eight. This takes the stream's first block of eight that
/// is a training seed, so it keeps that seed for the indices whose first
/// block is one (about 15 in 16).
#[must_use]
pub fn seed_from_index(i: u64) -> String {
	let mut x = i
		.wrapping_mul(0x9e37_79b9_7f4a_7c15)
		.wrapping_add(0x632b_e59b_d9b4_e019);
	let mut s = String::with_capacity(8);
	loop {
		s.clear();
		for _ in 0..8 {
			x ^= x >> 29;
			x = x.wrapping_mul(0xbf58_476d_1ce4_e5b9);
			s.push(char::from(SEED_CHARS[num::pick(x >> 32, SEED_CHARS.len())]));
		}
		if is_training_seed(&s) {
			return s;
		}
	}
}
