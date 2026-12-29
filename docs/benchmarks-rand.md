Performance comparison with `rand`
==================================

These runs compare urandom (commit `173b3d0` plus the
[AVX2 row shuffle](../src/rng/chacha/avx2.rs)) with [rand 0.10.5](https://docs.rs/rand/0.10.5/rand/).
Both crates use their default features. The benchmark ran on an AMD Ryzen 7 7800X3D
with rustc 1.103.0-nightly (2026-12-27, LLVM 23.1.8) on Linux x86-64.
The [benchmark configuration](../benchmarks/rand/.cargo/config.toml) sets
`-C target-cpu=native`. Each run used the same logical CPU.

Each timing is the median of five runs in **nanoseconds per 1,000 operations**.
Lower times are better. The last column compares throughput using
`(rand time / urandom time − 1) × 100%`. Positive values favor urandom.
Both generators are initialized outside the timed loop. Timing differences of
a few percent can vary with system load, compiler version and CPU features.

To repeat all three suites on Linux, choose an available logical CPU and run
the following from the repository root. Running Cargo inside the benchmark
directory picks up its compiler flags.

```sh
cd benchmarks/rand
for run in 1 2 3 4 5; do
    taskset -c 7 cargo +nightly bench -- --test-threads=1
done
```

ChaCha12
--------

The [ChaCha benchmarks](../benchmarks/rand/benches/chacha_rng.rs) compare
`rand::rngs::StdRng` with `urandom::new()`, which returns a wrapped `ChaCha12Rng`.
Both use ChaCha12 with AVX2 on this machine and generate four 64-byte blocks
per refill. Urandom leaves row B in place between quarter rounds and keeps
`BlockRngImpl::fill_bytes` out of line. Rand uses `chacha20` 0.10.2 and
`rand_core` 0.10.1.

| Operation | rand | urandom | urandom throughput vs rand |
|---|---:|---:|---:|
| `u32` | 1,060.66 | 1,014.21 | +4.6% |
| `u64` | 1,742.41 | 1,590.49 | +9.6% |
| `f64` | 1,992.23 | 1,818.16 | +9.6% |
| Fill 32 bytes | 6,760.35 | 6,956.10 | -2.8% |
| Fill 1 KiB | 197,690.54 | 198,355.40 | -0.3% |
| `u32` then fill 256 bytes | 48,792.03 | 48,724.06 | +0.1% |

Urandom's scalar throughput was 4.6% to 9.6% higher. The 1 KiB and mixed
workloads were within 1% of rand. Rand led on 32-byte fills in all five runs.
System load increased during the last two runs, so small differences in
the medians deserve caution.

The 32-byte case draws repeatedly from the cache. The 1 KiB case consumes four
whole refills per call. The mixed case draws one `u32` before each 256-byte fill,
moving the starting offset by four bytes each time. This exercises the path
that drains buffered bytes before generating more output.

Xoshiro256
----------

The [small generator benchmarks](../benchmarks/rand/benches/small_rng.rs)
compare `rand::rngs::SmallRng` with `urandom::rng::Xoshiro256Rng`.

| Operation | rand | urandom | urandom throughput vs rand |
|---|---:|---:|---:|
| `u32` | 623.27 | 634.40 | -1.8% |
| `u64` | 622.87 | 631.51 | -1.4% |
| `f64` | 765.93 | 727.23 | +5.3% |
| Fill 1 KiB | 82,658.26 | 82,119.67 | +0.7% |

Both generators use xoshiro256++ for `u64` on this 64-bit target.
Urandom uses xoshiro256+ for `u32` and `f64`, while rand uses xoshiro256++ for both.

Uniform integers
----------------

The [integer benchmarks](../benchmarks/rand/benches/uniform_int.rs) draw
`u32` values from `500..20000` using the same generators as the Xoshiro256
benchmarks. The one-off case passes the range on each call. The reusable case
constructs one sampler per batch of 1,000 draws.

| Operation | rand | urandom | urandom throughput vs rand |
|---|---:|---:|---:|
| One-off range | 1,131.84 | 964.04 | +17.4% |
| Reusable sampler | 1,012.63 | 980.84 | +3.2% |

Rand uses Lemire's unbiased method for the reusable sampler. With default
features, its one-off path uses Canon's method, which can introduce a small
bias. Enabling rand's optional `unbiased` feature changes that path.
Urandom uses the same unbiased multiply-and-reject algorithm in both cases
and computes the rejection threshold only when needed.
