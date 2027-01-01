Performance comparison with `rand`
==================================

These runs compare urandom with [rand 0.10.5](https://docs.rs/rand/0.10.5/rand/).
Both crates use their default features. The benchmark ran on an AMD Ryzen 7 7800X3D
with rustc 1.103.0-nightly (2026-12-27, LLVM 23.1.8) on Linux x86-64.
The [benchmark configuration](../benchmarks/rand/.cargo/config.toml) sets
`-C target-cpu=native`. Each run used the same logical CPU.

Each timing is the median of five runs in **nanoseconds per 1,000 operations**.
Lower times are better. The last column compares throughput using
`(rand time / urandom time − 1) × 100%`. Positive values favor urandom.
Both generators are initialized outside the timed loop. Timing differences of
a few percent can vary with system load, compiler version and CPU features.

Both `f64` rows measure `random::<f64>()` over `[0, 1)`. Rand's
[`StandardUniform`](https://docs.rs/rand/0.10.5/rand/distr/struct.StandardUniform.html)
uses 53 random bits and [urandom's](../src/distr/standard.rs) uses 52.

To repeat all three suites on Linux, choose an available logical CPU and run
the following from the repository root. Running Cargo inside the benchmark
directory picks up its compiler flags.

```sh
cd benchmarks/rand
cargo +nightly tree
for run in 1 2 3 4 5; do
    taskset -c 7 cargo +nightly bench -- --test-threads=1
done
```

ChaCha12
--------

The [ChaCha benchmarks](../benchmarks/rand/benches/chacha_rng.rs) compare
`rand::rngs::StdRng` with `urandom::new()`, which returns a wrapped `ChaCha12Rng`.
Both use ChaCha12 with AVX2 on this machine and generate four 64-byte blocks
per refill. Rand uses `chacha20` 0.10.2 and `rand_core` 0.10.1.

| Operation | rand | urandom | urandom throughput vs rand |
|---|---:|---:|---:|
| `u32` | 1,026.50 | 998.67 | +2.8% |
| `u64` | 1,741.13 | 1,583.83 | +9.9% |
| `f64` | 1,985.94 | 1,816.04 | +9.4% |
| Fill 32 bytes | 6,697.49 | 5,985.89 | +11.9% |
| Fill 1 KiB | 191,488.96 | 198,516.74 | -3.5% |
| `u32` then fill 256 bytes | 48,902.76 | 49,067.39 | -0.3% |

The `u32` difference was small compared with the variation between runs.
For `u64` and `f64`, urandom reads eight buffered bytes in one load, while rand
combines two `u32` words.

Urandom inlines only the copy that runs when enough bytes are buffered.
Seven out of eight consecutive 32-byte fills take this fast path.
At 1 KiB, the exact cause is unclear and may be CPU-specific.
Alternating a `u32` draw with a 256-byte fill was effectively a tie.

Xoshiro256
----------

The [small generator benchmarks](../benchmarks/rand/benches/small_rng.rs)
compare `rand::rngs::SmallRng` with `urandom::rng::Xoshiro256Rng`.

Each scalar benchmark sums 1,000 calls to `random()` and passes the sum
to `black_box` once. Integers use wrapping addition. These timings include
the cost of summation and allow the compiler to optimize across draws.

Each fill benchmark reuses one 1 KiB buffer to keep the working set small.
It passes the buffer to `black_box` after every fill so each write stays observable.

| Operation | rand | urandom | urandom throughput vs rand |
|---|---:|---:|---:|
| `u32` | 725.58 | 595.15 | +21.9% |
| `u64` | 611.12 | 611.15 | 0.0% |
| `f64` | 735.69 | 651.61 | +12.9% |
| Fill 1 KiB | 82,327.35 | 81,867.03 | +0.6% |

Both generators use xoshiro256++ for `u64` on this 64-bit target.
Urandom uses xoshiro256+ for `u32` and `f64`, while rand uses xoshiro256++ for both.

Uniform integers
----------------

The [integer benchmarks](../benchmarks/rand/benches/uniform_int.rs) draw
`u32` values from `500..20000` using the Xoshiro256 generator.
The one-off case passes the range on each call. The reusable case
constructs one sampler per batch of 1,000 draws.

For this `u32` range, [rand](https://docs.rs/rand/0.10.5/src/rand/distr/uniform_int.rs.html)
draws 32-bit words. Its reusable sampler uses Lemire's unbiased method.
The one-off path uses Canon's method, which trades a negligible amount of bias for performance.
Rand's `unbiased` feature guarantees exact uniformity.

[Urandom](../src/distr/uniform/int.rs) uses the same unbiased multiply-and-reject
algorithm for both one-off ranges and reusable samplers. It draws 64-bit words
and computes the rejection threshold only when needed.

| Operation | rand | urandom | urandom throughput vs rand |
|---|---:|---:|---:|
| One-off range | 1,122.44 | 959.26 | +17.0% |
| Reusable sampler | 1,011.24 | 975.46 | +3.7% |

Xoshiro256 already produces 64 bits per step. Using the full word saves
urandom a few instructions per draw on this CPU. In a separate test,
asking rand for a `u64` in the same range closed most of the gap for
one-off draws. Urandom's smaller lead with a reusable sampler held up
across all five runs.
