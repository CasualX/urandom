use super::*;

// 256-bit-key vectors from draft-strombergson-chacha-test-vectors-01, TC1.
// https://datatracker.ietf.org/doc/html/draft-strombergson-chacha-test-vectors-01
#[test]
fn reduced_round_test_vectors() {
	#[track_caller]
	fn check<const N: usize>(expected: [u32; 16]) {
		let mut state = ChaChaState::<N>::new([0; 8], 0, 0);
		let mut result = Default::default();
		chacha_block(&mut state, &mut result);
		assert_eq!(expected, result[0]);
	}

	check::<8>([
		0x2fef003e, 0xd6405f89, 0xe8b85b7f, 0xa1a5091f,
		0xc30e842c, 0x3b7f9ace, 0x88e11b18, 0x1e1a71ef,
		0x72e14c98, 0x416f21b9, 0x6753449f, 0x19566d45,
		0xa3424a31, 0x01b086da, 0xb8fd7b38, 0x42fe0c0e,
	]);
	check::<12>([
		0x6a9af49b, 0x53f95507, 0x12ce1f81, 0xd583265f,
		0xbbc32904, 0x1474e049, 0xa589007e, 0x5f15ae2e,
		0x79f86405, 0xc0e37ad2, 0x3428e82c, 0x798cfaac,
		0x2c9f623a, 0x1969dea0, 0x2fe80b61, 0xbe261341,
	]);
	check::<20>([
		0xade0b876, 0x903df1a0, 0xe56a5d40, 0x28bd8653,
		0xb819d2bd, 0x1aed8da0, 0xccef36a8, 0xc70d778b,
		0x7c5941da, 0x8d485751, 0x3fe02477, 0x374ad8b8,
		0xf4b8436a, 0x1ca11815, 0x69b687c3, 0x8665eeb2,
	]);
}

#[track_caller]
fn compare_with_slp<const N: usize>(backend: fn(&mut ChaChaState<N>, &mut [[u32; 16]; CN])) {
	let states = [
		ChaChaState::new([0; 8], 0, 0),
		ChaChaState::new([u32::MAX; 8], 1, u64::MAX),
		ChaChaState::new(
			[0x03020100, 0x07060504, 0x0b0a0908, 0x0f0e0d0c, 0x13121110, 0x17161514, 0x1b1a1918, 0x1f1e1d1c],
			0x0123456789abcdef,
			0xfedcba9876543210,
		),
		ChaChaState::new([0x55555555, 0xaaaaaaaa, 0xdeadbeef, 0x01234567, 0x89abcdef, 1, 2, 3], u64::MAX - 4, 42),
	];

	for state in states {
		let mut expected_state = state.clone();
		let mut expected = Default::default();
		slp::block(&mut expected_state, &mut expected);

		let mut actual_state = state;
		let mut actual = Default::default();
		backend(&mut actual_state, &mut actual);

		assert_eq!(actual, expected);
		assert_eq!(actual_state.get_counter(), expected_state.get_counter());
		assert_eq!(actual_state.get_stream(), expected_state.get_stream());
	}
}

#[test]
fn selected_backend_matches_slp() {
	compare_with_slp::<8>(chacha_block);
	compare_with_slp::<12>(chacha_block);
	compare_with_slp::<20>(chacha_block);
}

#[cfg(all(any(target_arch = "x86", target_arch = "x86_64"), target_feature = "sse2"))]
#[test]
fn sse2_matches_slp() {
	compare_with_slp::<8>(sse2::block);
	compare_with_slp::<12>(sse2::block);
	compare_with_slp::<20>(sse2::block);
}

#[cfg(all(any(target_arch = "x86", target_arch = "x86_64"), target_feature = "avx2"))]
#[test]
fn avx2_matches_slp() {
	compare_with_slp::<8>(avx2::block);
	compare_with_slp::<12>(avx2::block);
	compare_with_slp::<20>(avx2::block);
}

#[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
#[test]
fn neon_matches_slp() {
	compare_with_slp::<8>(neon::block);
	compare_with_slp::<12>(neon::block);
	compare_with_slp::<20>(neon::block);
}

#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
#[test]
fn wasm32_simd128_matches_slp() {
	compare_with_slp::<8>(wasm32::block);
	compare_with_slp::<12>(wasm32::block);
	compare_with_slp::<20>(wasm32::block);
}

#[test]
fn counter_wraps() {
	let mut state = ChaChaState::<20>::new([0; 8], u64::MAX - 3, 0);
	let mut result = Default::default();
	chacha_block(&mut state, &mut result);
	assert_eq!(state.get_counter(), 0);
}

#[test]
fn split_starts_the_next_stream_from_the_beginning() {
	fn check<const N: usize>() where ChaChaRng<N>: SecureRng {
		// The last stream wraps to stream zero, just like a freshly seeded generator.
		let state = ChaChaState::<N>::new([42; 8], u64::MAX, u64::MAX);
		let mut current = Random::from(ChaChaRng { inner: BlockRngImpl::new(state, 0) });
		let first = ChaChaRng::<N>::from_seed([42; 8]).next_u64();
		for offset in 0..=2 * mem::size_of::<ChaChaOutput>() {
			let mut coordinator = current.clone();
			let mut child = coordinator.split();
			assert_eq!(child.next_u64(), current.clone().next_u64());
			assert_eq!(coordinator.inner.buffered(), 0);
			assert_eq!(coordinator.next_u64(), first, "ChaCha{N} at {offset}");
			current.fill_bytes(&mut [0]);
		}
	}

	check::<8>();
	check::<12>();
	check::<20>();
}

#[test]
fn debug_redacts_secret_state() {
	let state = ChaChaState::<20>::new([0xdeadbeef; 8], 1, 0);
	let rng = ChaChaRng { inner: BlockRngImpl::new(state, 0) };
	let debug = format!("{rng:?}");
	assert_eq!(debug, "ChaChaRng { .. }");
	assert!(!debug.contains("deadbeef"));
}

#[test]
fn chacha20_test_vectors() {
	#[track_caller]
	fn check(state: ChaChaState<20>, expected: [u32; 16]) {
		let mut result = Default::default();
		chacha_block(&mut state.clone(), &mut result);
		println!("state: {:?},\nresult: [\n\t{:x?},\n\t{:x?},\n\t{:x?},\n\t{:x?},\n]", state, result[0], result[1], result[2], result[3]);
		assert_eq!(expected, result[0]);
	}
	check(
		ChaChaState::new([0x03020100, 0x07060504, 0x0b0a0908, 0x0f0e0d0c, 0x13121110, 0x17161514, 0x1b1a1918, 0x1f1e1d1c], 0x0900000000000001, 0x000000004a000000),
		[
			0xe4e7f110, 0x15593bd1, 0x1fdd0f50, 0xc47120a3,
			0xc7f4d1c7, 0x0368c033, 0x9aaa2204, 0x4e6cd4c3,
			0x466482d2, 0x09aa9f07, 0x05d7c214, 0xa2028bd9,
			0xd19c12b5, 0xb94e16de, 0xe883d0cb, 0x4e3c50a2,
		]
	);
	check(
		ChaChaState::new([0, 0, 0, 0, 0, 0, 0, 0], 0, 0),
		[
			0xade0b876, 0x903df1a0, 0xe56a5d40, 0x28bd8653,
			0xb819d2bd, 0x1aed8da0, 0xccef36a8, 0xc70d778b,
			0x7c5941da, 0x8d485751, 0x3fe02477, 0x374ad8b8,
			0xf4b8436a, 0x1ca11815, 0x69b687c3, 0x8665eeb2,
		]
	);
	check(
		ChaChaState::new([0, 0, 0, 0, 0, 0, 0, 0], 1, 0),
		[
			0xbee7079f, 0x7a385155, 0x7c97ba98, 0x0d082d73,
			0xa0290fcb, 0x6965e348, 0x3e53c612, 0xed7aee32,
			0x7621b729, 0x434ee69c, 0xb03371d5, 0xd539d874,
			0x281fed31, 0x45fb0a51, 0x1f0ae1ac, 0x6f4d794b,
		]
	);
	check(
		ChaChaState::new([0, 0, 0, 0, 0, 0, 0, 0x01000000], 1, 0),
		[
			0x2452eb3a, 0x9249f8ec, 0x8d829d9b, 0xddd4ceb1,
			0xe8252083, 0x60818b01, 0xf38422b8, 0x5aaa49c9,
			0xbb00ca8e, 0xda3ba7b4, 0xc4b592d1, 0xfdf2732f,
			0x4436274e, 0x2561b3c8, 0xebdd4aa6, 0xa0136c00,
		]
	);
	check(
		ChaChaState::new([0x0000ff00, 0, 0, 0, 0, 0, 0, 0], 2, 0),
		[
			0xfb4dd572, 0x4bc42ef1, 0xdf922636, 0x327f1394,
			0xa78dea8f, 0x5e269039, 0xa1bebbc1, 0xcaf09aae,
			0xa25ab213, 0x48a6b46c, 0x1b9d9bcb, 0x092c5be6,
			0x546ca624, 0x1bec45d5, 0x87f47473, 0x96f0992e,
		]
	);
	check(
		ChaChaState::new([0, 0, 0, 0, 0, 0, 0, 0], 0, 0x0200000000000000),
		[
			0x374dc6c2, 0x3736d58c, 0xb904e24a, 0xcd3f93ef,
			0x88228b1a, 0x96a4dfb3, 0x5b76ab72, 0xc727ee54,
			0x0e0e978a, 0xf3145c95, 0x1b748ea8, 0xf786c297,
			0x99c28f5f, 0x628314e8, 0x398a19fa, 0x6ded1b53,
		]
	);
}

#[cfg(feature = "getrandom")]
#[test]
fn test_randomness() {
	let mut rand = ChaCha20Rng::new();
	let mut words1 = [0; 16 * CN];
	for i in 0..16 * CN {
		words1[i] = rand.next_u32();
	}
	let mut words2 = [0; 16 * CN];
	for i in 0..16 * CN {
		words2[i] = rand.next_u32();
	}
	assert_ne!(words1, words2);
}

#[cfg(feature = "getrandom")]
#[test]
fn test_fill_bytes() {
	crate::rng::tests::check_fill_bytes(&mut ChaCha20Rng::new());
}

#[test]
fn fill_bytes_uses_little_endian_word_order() {
	let expected = [
		0xbee7079f, 0x7a385155, 0x7c97ba98, 0x0d082d73,
		0xa0290fcb, 0x6965e348, 0x3e53c612, 0xed7aee32,
		0x7621b729, 0x434ee69c, 0xb03371d5, 0xd539d874,
		0x281fed31, 0x45fb0a51, 0x1f0ae1ac, 0x6f4d794b,
	].map(u32::to_le_bytes);

	let mut rand = ChaCha20Rng::from_seed([0; 8]);
	let mut output = [0u8; 64];
	rand.fill_bytes(&mut output);

	assert_eq!(output, expected.as_flattened());
}

#[inline]
fn stable_digest(bytes: &[u8]) -> u64 {
	bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, &byte| {
		(hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
	})
}

#[test]
fn fill_block_boundary_vectors() {
	let expected = [
		(255, 0x6c41_6acb_0be4_591b, 0xc90c_bac1_9958_3d34),
		(256, 0xd781_a605_3503_8add, 0x27c9_0cba_c199_583d),
		(257, 0x34d7_fad9_1504_faa0, 0x5127_c90c_bac1_9958),
		(512, 0x8006_91fc_bef0_30a1, 0x092d_05fb_f7f0_0639),
		(513, 0x7b5a_a878_7222_9248, 0x1509_2d05_fbf7_f006),
	];

	let mut master = ChaCha12Rng::from_seed_u64(42);
	let _ = master.next_u32();

	for (len, expected_digest, expected_next) in expected {
		let mut rand = master.clone();
		let mut bytes = [0u8; 513];
		rand.fill_bytes(&mut bytes[..len]);
		assert_eq!(stable_digest(&bytes[..len]), expected_digest, "length {len}");
		assert_eq!(rand.next_u64(), expected_next, "next value after length {len}");
	}
}

#[test]
fn word_draws_follow_the_byte_stream() {
	fn check<const N: usize>() where ChaChaRng<N>: SecureRng {
		const LEN: usize = 2 * mem::size_of::<ChaChaOutput>();
		let mut rand = ChaChaRng::<N>::from_seed_u64(42);
		let bytes = rand.clone().random_bytes::<{ LEN + 16 }>();
		for offset in 0..=LEN {
			let mut a = rand.clone();
			assert_eq!(a.next_u32().to_le_bytes(), bytes[offset..offset + 4], "ChaCha{N} at {offset}");
			assert_eq!(a.random_bytes::<8>(), bytes[offset + 4..offset + 12]);

			let mut b = rand.clone();
			assert_eq!(b.next_u64().to_le_bytes(), bytes[offset..offset + 8], "ChaCha{N} at {offset}");
			assert_eq!(b.random_bytes::<8>(), bytes[offset + 8..offset + 16]);

			rand.fill_bytes(&mut [0]);
		}
	}

	check::<8>();
	check::<12>();
	check::<20>();
}

#[test]
fn cached_fills_preserve_stream_order() {
	const LEN: usize = 2 * mem::size_of::<ChaChaOutput>();
	let mut rand = ChaCha12Rng::from_seed_u64(42);
	let mut whole = rand.clone();
	let expected = whole.random_bytes::<LEN>();

	for chunk in expected.chunks_exact(32) {
		assert_eq!(rand.random_bytes::<32>(), chunk);
	}
	assert_eq!(rand.next_u64(), whole.next_u64());
}

#[test]
fn consecutive_fills_preserve_stream_order() {
	fn check<const N: usize>() where ChaChaRng<N>: SecureRng {
		// Two full caches and a trailing byte, split at every possible offset.
		const LEN: usize = 2 * mem::size_of::<ChaChaOutput>() + 1;
		let mut whole = ChaChaRng::<N>::from_seed_u64(42);
		let expected = whole.random_bytes::<LEN>();
		let next = whole.next_u64();

		for split in 0..=LEN {
			let mut rand = ChaChaRng::<N>::from_seed_u64(42);
			let mut bytes = [0; LEN];
			rand.fill_bytes(&mut bytes[..split]);
			rand.fill_bytes(&mut bytes[split..]);
			assert_eq!(bytes, expected, "ChaCha{N} split at {split}");
			assert_eq!(rand.next_u64(), next, "ChaCha{N} after split at {split}");
		}
	}

	check::<8>();
	check::<12>();
	check::<20>();
}

#[cfg(all(feature = "getrandom", feature = "serde"))]
#[test]
fn serde() {
	crate::rng::tests::check_serde_initial_state(ChaCha12Rng::new());
	crate::rng::tests::check_serde_middle_state(ChaCha12Rng::new());
}

#[cfg(feature = "serde")]
#[test]
fn serde_requires_matching_round_count() {
	fn check<const N: usize>() where ChaChaRng<N>: SecureRng {
		let mut rand = ChaChaRng::<N>::from_seed_u64(42);
		let initial = serde_json::to_value(&rand).unwrap();
		let _ = rand.next_u32();
		let cached = serde_json::to_value(&rand).unwrap();

		for mut saved in [initial, cached] {
			assert_eq!(serde_json::from_value::<ChaCha8Rng>(saved.clone()).is_ok(), N == 8);
			assert_eq!(serde_json::from_value::<ChaCha12Rng>(saved.clone()).is_ok(), N == 12);
			assert_eq!(serde_json::from_value::<ChaCha20Rng>(saved.clone()).is_ok(), N == 20);

			saved.as_object_mut().unwrap().remove("rounds");
			assert!(serde_json::from_value::<ChaChaRng<N>>(saved).is_err());
		}
	}

	check::<8>();
	check::<12>();
	check::<20>();
}

#[cfg(feature = "serde")]
#[test]
fn serde_preserves_byte_position() {
	fn check<const N: usize>() where ChaChaRng<N>: SecureRng {
		let state = ChaChaState::<N>::new([42; 8], u64::MAX, 0x1234_5678_9abc_def0);
		let mut rand = Random::from(ChaChaRng { inner: BlockRngImpl::new(state, 0) });
		for offset in 0..=2 * mem::size_of::<ChaChaOutput>() {
			let saved = serde_json::to_value(&rand).unwrap();
			let words: [u32; 12] = serde_json::from_value(saved["state"].clone()).unwrap();
			let counter = u64::MAX.wrapping_add(offset as u64 / 64);
			assert_eq!(&words[8..], &[counter as u32, (counter >> 32) as u32, 0x9abc_def0, 0x1234_5678]);
			assert_eq!(saved["index"], offset % 64);

			let mut restored: Random<ChaChaRng<N>> = serde_json::from_value(saved.clone()).unwrap();
			assert_eq!(serde_json::to_value(&restored).unwrap(), saved);
			let mut original = rand.clone();
			let mut child = original.split();
			let mut restored_child = restored.split();
			assert_eq!(restored_child.random_bytes::<257>(), child.random_bytes::<257>(), "ChaCha{N} at {offset}");
			assert_eq!(restored.next_u64(), original.next_u64());
			let (mut left, mut right) = original.fork();
			let (mut restored_left, mut restored_right) = restored.fork();
			assert_eq!(restored_left.next_u64(), left.next_u64());
			assert_eq!(restored_right.next_u64(), right.next_u64());
			rand.fill_bytes(&mut [0]);
		}
	}

	check::<8>();
	check::<12>();
	check::<20>();
}

#[cfg(feature = "serde")]
#[test]
fn serde_refills_from_the_current_block() {
	// Stop eight bytes into each block of the original batch.
	const OFFSET: u32 = 8;
	let mut rand = ChaCha12Rng::from_seed_u64(42);
	rand.fill_bytes(&mut [0; OFFSET as usize]);
	for block in 0..CN {
		let saved = serde_json::to_value(&rand).unwrap();
		let mut restored: Random<ChaCha12Rng> = serde_json::from_value(saved).unwrap();

		// Each consumed block makes room for one fresh block in the new batch.
		let unread = rand.inner.buffered();
		let fresh = block as u32 * BLOCK_BYTES;
		assert_eq!(restored.inner.buffered(), unread + fresh);
		assert_eq!(restored.inner.buffered(), CN as u32 * BLOCK_BYTES - OFFSET);

		let mut original = rand.clone();
		assert_eq!(restored.random_bytes::<{ 64 * CN }>(), original.random_bytes::<{ 64 * CN }>());
		rand.fill_bytes(&mut [0; BLOCK_BYTES as usize]);
	}
}

#[cfg(feature = "serde")]
#[test]
fn serde_normalizes_byte_offset() {
	let state = ChaChaState::<12>::new([42; 8], u64::MAX, 7);
	let start = Random::from(ChaChaRng { inner: BlockRngImpl::new(state, 0) });
	let mut saved = serde_json::to_value(&start).unwrap();
	for index in [64, 65, 255, 256, 257, 513] {
		saved["index"] = index.into();
		let mut restored: Random<ChaCha12Rng> = serde_json::from_value(saved.clone()).unwrap();
		let mut expected = start.clone();
		expected.fill_bytes(&mut [0; 513][..index]);
		assert_eq!(serde_json::to_value(&restored).unwrap(), serde_json::to_value(&expected).unwrap());
		assert_eq!(restored.next_u64(), expected.next_u64());
	}

	saved["index"] = u32::MAX.into();
	let restored: ChaCha12Rng = serde_json::from_value(saved).unwrap();
	let normalized = serde_json::to_value(restored).unwrap();
	assert_eq!(normalized["state"][8], (u32::MAX / 64) - 1);
	assert_eq!(normalized["state"][9], 0);
	assert_eq!(normalized["index"], 63);
}

#[cfg(feature = "serde")]
#[test]
fn deserialize_v1_middle_state() {
	let saved = include_str!("chacha12-midstate-v1.json");
	let mut rand: crate::Random<ChaCha12Rng> = serde_json::from_str(saved).unwrap();
	assert_eq!(rand.next_u64(), 9316889689305211805);
}
