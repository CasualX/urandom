#![feature(test)]

extern crate test;

use core::mem::size_of;
use rand::prelude::*;
use test::{black_box, Bencher};

const RAND_BENCH_N: u64 = 1000;
const BYTES_LEN: usize = 1024;

#[bench]
fn fill_bytes_rand(b: &mut Bencher) {
	let mut rng: SmallRng = rand::make_rng();
	let mut buf = [0u8; BYTES_LEN];

	b.bytes = BYTES_LEN as u64 * RAND_BENCH_N;
	b.iter(|| {
		for _ in 0..RAND_BENCH_N {
			rng.fill_bytes(&mut buf);
			black_box(&buf);
		}
	});
}

#[bench]
fn fill_bytes_urandom(b: &mut Bencher) {
	let mut rand = urandom::rng::Xoshiro256Rng::new();
	let mut buf = [0u8; BYTES_LEN];

	b.bytes = BYTES_LEN as u64 * RAND_BENCH_N;
	b.iter(|| {
		for _ in 0..RAND_BENCH_N {
			rand.fill_bytes(&mut buf);
			black_box(&buf);
		}
	});
}

// Consume the sum once per batch so the compiler can optimize across draws.
#[bench]
fn u32_rand(b: &mut Bencher) {
	let mut rng: SmallRng = rand::make_rng();

	b.bytes = size_of::<u32>() as u64 * RAND_BENCH_N;
	b.iter(move || {
		let mut sum = 0u32;
		for _ in 0..RAND_BENCH_N {
			sum = sum.wrapping_add(rng.random::<u32>());
		}
		black_box(sum);
	});
}

#[bench]
fn u32_urandom(b: &mut Bencher) {
	let mut rand = urandom::rng::Xoshiro256Rng::new();

	b.bytes = size_of::<u32>() as u64 * RAND_BENCH_N;
	b.iter(move || {
		let mut sum = 0u32;
		for _ in 0..RAND_BENCH_N {
			sum = sum.wrapping_add(rand.random::<u32>());
		}
		black_box(sum);
	});
}

#[bench]
fn u64_rand(b: &mut Bencher) {
	let mut rng: SmallRng = rand::make_rng();

	b.bytes = size_of::<u64>() as u64 * RAND_BENCH_N;
	b.iter(move || {
		let mut sum = 0u64;
		for _ in 0..RAND_BENCH_N {
			sum = sum.wrapping_add(rng.random::<u64>());
		}
		black_box(sum);
	});
}

#[bench]
fn u64_urandom(b: &mut Bencher) {
	let mut rand = urandom::rng::Xoshiro256Rng::new();

	b.bytes = size_of::<u64>() as u64 * RAND_BENCH_N;
	b.iter(move || {
		let mut sum = 0u64;
		for _ in 0..RAND_BENCH_N {
			sum = sum.wrapping_add(rand.random::<u64>());
		}
		black_box(sum);
	});
}

#[bench]
fn f64_rand(b: &mut Bencher) {
	let mut rng: SmallRng = rand::make_rng();

	b.bytes = size_of::<f64>() as u64 * RAND_BENCH_N;
	b.iter(move || {
		let mut sum = 0.0;
		for _ in 0..RAND_BENCH_N {
			sum += rng.random::<f64>();
		}
		black_box(sum);
	});
}

#[bench]
fn f64_urandom(b: &mut Bencher) {
	let mut rand = urandom::rng::Xoshiro256Rng::new();

	b.bytes = size_of::<f64>() as u64 * RAND_BENCH_N;
	b.iter(move || {
		let mut sum = 0.0;
		for _ in 0..RAND_BENCH_N {
			sum += rand.random::<f64>();
		}
		black_box(sum);
	});
}
