# Why I built urandom

I started urandom as a fork of [`rand`]. I wanted to find common operations
in one place and to own the random state I was using. I liked rand's
distribution model, so I kept it and built the rest of the API around
a single object, `Random`.

This comparison covers the development version of urandom 1.0.0-alpha.5 and
rand 0.10.5, both with default features. Urandom requires Rust 1.95 or
newer and rand requires Rust 1.85 or newer.

## One place to look

This example uses rand to roll a die, pick a color and shuffle a list.

```rust
use rand::prelude::*;

let mut rng = rand::rng();

let roll: u32 = rng.random_range(1..=6);
let colors = ["red", "green", "blue"];
let color = colors.choose(&mut rng).unwrap();

let mut numbers: Vec<_> = (1..=10).collect();
numbers.shuffle(&mut rng);
```

Rand's [prelude] brings all three traits into scope. `RngExt` provides
`random_range`, `IndexedRandom` provides `choose` and `SliceRandom` provides
`shuffle`. My frustration is that you still need to know whether to look
for an operation on the generator, the collection or an iterator.

In urandom, the same methods live on `Random`.

```rust
let mut rng = urandom::new();
// rng: urandom::Random<urandom::rng::ChaCha12Rng>

let roll: u32 = rng.uniform(1..=6);
let colors = ["red", "green", "blue"];
let color = rng.choose(&colors).unwrap();

let mut numbers: Vec<_> = (1..=10).collect();
rng.shuffle(&mut numbers);
```

With a `Random`, IDE completion shows `random`, `uniform`, `chance`, `choose`,
`shuffle`, `sample` and the other sampling methods in one place.
This is the main reason urandom exists.

## Random state should be visible

`rand::rng()` returns a handle to a [thread-local generator] based on ChaCha12.
Two handles on the same thread draw from the same stream. The generator
periodically reseeds itself from the operating system.

Rand also makes it easy to own a generator. For example,
[`rand::make_rng::<rand::rngs::StdRng>()`][make_rng] returns an independent
`StdRng`. With default features it draws the seed from the thread-local
generator. With `thread_rng` disabled and `sys_rng` enabled, it uses `SysRng`.

Each call to `urandom::new()` creates a fresh ChaCha12 generator owned by
the caller. For non-cryptographic use, Xoshiro256 can be selected explicitly.

```rust
let mut secure = urandom::new();
let mut fast = urandom::rng::Xoshiro256Rng::new();
```

With the default `getrandom` feature, both are seeded from the operating
system through the [`getrandom`] crate.

I prefer this ownership model because it makes it clear which calls
advance the generator's state.

## Smaller contract

Rand's `TryRng` and `Rng` traits let libraries accept generators from other
crates. [`rand_distr`] builds on the same interface and adds a much larger
collection of distributions. Rand is a good fit for applications that need
a third-party generator or a distribution from that collection.

Urandom's [`Rng` trait](../src/rng.rs) is sealed. That limitation lets me
design the generator and consumer APIs together. Callers can still implement
`Distribution` for their own types. Both crates let you pass a distribution
to `sample` by value or by reference.

The [generator guide](choose-rng.md) covers Xoshiro256, SplittableRandom for
forking streams, and ChaCha8, ChaCha12 and ChaCha20. Urandom includes uniform,
normal, log-normal, exponential, triangular and Bernoulli distributions.

## Small probabilities and exact ratios

Both crates sample `random::<f64>()` on an evenly spaced grid in `[0, 1)`.
Rand uses 53 random bits and urandom uses 52. For `f32` the counts are
24 and 23 respectively.

For rare events, `rng.chance(p)` compares `p` with a sample from
[`Float01`](../src/distr/float01.rs), whose spacing gets finer toward zero.
For example, `chance(1e-20)` can succeed. Rand's `random_bool` uses a
[`Bernoulli`] threshold in multiples of `2^-64`, so `random_bool(1e-20)`
always returns `false`.

Integer ratios can be sampled exactly with `chance_ratio`. For example,
`rng.chance_ratio(1, 3)` draws uniformly from `0..3` and succeeds on zero.
That gives exactly one chance in three.
Rand's [`random_ratio`] converts the ratio to `f64` and uses the same
64-bit threshold as `random_bool`, so one third is approximate.

## Reproducible replays

My primary use case is deterministic video game replays. A recorded seed
needs to reproduce the same stream on another machine.

Rand's [reproducibility policy] distinguishes two kinds of deterministic
[generators].

- `SmallRng` and `StdRng` can change algorithms in any release. Today
  `SmallRng` uses xoshiro128++ on 32-bit targets and xoshiro256++ on
  64-bit targets.
- Named generators such as `Xoshiro256PlusPlus` and `ChaCha12Rng` are
  portable. Rand expects their output to agree across platforms and patch
  releases. The named ChaCha generators require the optional `chacha` feature.

Rand also aims for portability when sampling ranges. Its [`usize` sampler]
uses 32-bit draws whenever the bounds allow it, even on 64-bit targets.
Urandom supports both `usize` and `isize` ranges and produces the same results
on 32-bit and 64-bit targets for ranges with fewer than `2^32` values
that fit on both.

`urandom::seeded(seed)` always selects Xoshiro256. All of urandom's documented
deterministic generators [preserve their streams](../src/rng.rs) across
SemVer-compatible releases given the same seed or state and the same sequence
of low-level calls and arguments. With `serde` enabled, this guarantee also
covers [saved generator state][Serde data model].

Both projects allow sampling algorithms to change in a minor release.
Urandom preserves their results across patch releases on a best-effort
basis. Pin the minor version for replays that depend on higher-level
operations such as `shuffle`.

## Performance

The [benchmarks] compare urandom with rand 0.10.5 on a Ryzen 7 7800X3D.
The throughput differences are based on the median time for each operation
across five runs and depend on the CPU, compiler and workload.

- With ChaCha12, urandom produced 3% more `u32`, 10% more `u64` and 9% more
  `f64` values per second. Throughput was 12% higher for 32-byte fills,
  3.5% lower for 1 KiB fills and within 1% of rand's for the mixed workload.
- With Xoshiro256, urandom generated and summed 22% more `u32` and 13% more
  `f64` values per second. Throughput for `u64` sums and 1 KiB fills was
  within 1% of rand's.
- For `u32` values in `500..20000`, urandom sampled 17% more values per
  second with a one-off range and 4% more with a reusable sampler.

Both `f64` comparisons measure the default grids described above. For this
integer range, urandom uses 64-bit draws and unbiased sampling in both
cases. Rand uses 32-bit draws and its one-off path can introduce a small
bias with default features.

## Try urandom

If you also want random state to be explicit, common operations to be easy to find,
and a crate focused on the consumer experience, give urandom a try.
Those are the choices I want in my own projects and the reason I continue to build it.
I hope it makes randomness a small, well-shaped part of your program.

[`rand`]: https://docs.rs/rand/0.10.5/rand/
[prelude]: https://docs.rs/rand/0.10.5/rand/prelude/
[thread-local generator]: https://docs.rs/rand/0.10.5/rand/rngs/struct.ThreadRng.html
[make_rng]: https://docs.rs/rand/0.10.5/rand/fn.make_rng.html
[`Bernoulli`]: https://docs.rs/rand/0.10.5/rand/distr/struct.Bernoulli.html#precision
[`random_ratio`]: https://docs.rs/rand/0.10.5/src/rand/distr/bernoulli.rs.html#143-151
[reproducibility policy]: https://rust-random.github.io/book/crate-reprod.html
[generators]: https://docs.rs/rand/0.10.5/rand/rngs/
[`usize` sampler]: https://docs.rs/rand/0.10.5/rand/distr/uniform/struct.UniformUsize.html
[`rand_distr`]: https://docs.rs/rand_distr/latest/rand_distr/
[`getrandom`]: https://docs.rs/getrandom/0.3.4/getrandom/
[benchmarks]: benchmarks-rand.md
[Serde data model]: serde.md
