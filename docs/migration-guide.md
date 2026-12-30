# Migrating to urandom 1.0

The 1.0 prereleases require Rust 1.95 or newer.

Update the dependency first:

```toml
[dependencies]
urandom = "1.0.0-alpha.5"
```

## Upgrading to 1.0.0-alpha.5

For exact replays of existing recordings, pin the version that created them.

### Saved state

- [ChaCha snapshots](serde.md#chacha) now store `rounds`, a 12-word `state` and the byte offset
  `index` within the current block. Cached output is regenerated on restore. Earlier snapshots
  cannot be loaded directly.
- [Uniform integer samplers](serde.md#uniform-integers) now store inclusive `low` and `high` bounds.
  Rebuild integer, `char` and `Duration` samplers from their original bounds. Formats that omit
  field names can silently read an old range length as the new upper bound.

### Generic code

- Use `R: ForkRng` for `fork()`, `R: JumpRng` for `jump()`, and `R: JumpRng + Clone` for `split()`. The two traits are independent.
  `SplittableRandom` implements only `ForkRng`. `SystemRng` implements neither trait.
- For `chance_ratio`, use `T: Default + PartialOrd + SampleUniform<Sampler = UniformInt<T>>`.
  Calls with primitive integers are unchanged.

### Reproducible output

- ChaCha's `fill_bytes`, `next_u32` and `next_u64` consume one continuous byte stream.
  Word reads use little-endian order and preserve every byte across buffer boundaries.
- ChaCha's `jump()` starts the next stream at block counter 1. `split()` returns the current
  stream at its exact byte position and advances the caller to the start of the next stream.
- `Xoshiro256Rng::from_seed([0; 4])` now uses `[1, 0, 0, 0]` to avoid an all-zero stream.
- `Triangular` avoids intermediate overflow on large finite ranges, and `LogNormal::from_mean_cv`
  preserves small coefficients of variation. Both changes can affect sampled values.

## Migrating from 0.2.2

### Rename consumer methods

Most application code can be migrated with these replacements:

| 0.2.2 | 1.0 |
|---|---|
| `rand.next::<T>()`  | `rand.random::<T>()` |
| `rand.range(a..b)`  | `rand.uniform(a..b)` |
| `rand.single(iter)` | `rand.choose_iter(iter)` |
| `rand.multiple(iter, buf)` | `rand.choose_multiple(iter, buf)` |
| `rand.next_u32()` | `rand.random::<u32>()` |
| `rand.next_u64()` | `rand.random::<u64>()` |
| `rand.next_f32()` | `rand.uniform(1_f32..2_f32)` |
| `rand.next_f64()` | `rand.uniform(1_f64..2_f64)` |

`Random<R>` no longer implements `std::io::Read`; use `fill_bytes` instead:

```rust
let mut bytes = [0_u8; 32];
rand.fill_bytes(&mut bytes);
```

The byte-generation methods now operate specifically on bytes. `random_bytes` returns a const-generic byte array:

```rust
let bytes = rand.random_bytes::<32>();
```

Enable the optional `dataview` feature and use `fill_data`, `fill_data_uninit`, or `random_data`
when generating arbitrary plain-data types from their native in-memory representation.

`getentropy` and `getentropy_uninit` likewise now accept byte buffers only.

The low-level operations were removed from the `Random` struct.

### Rename concrete generators

Concrete generator replacements are:

| 0.2.2 | 1.0 |
|---|---|
| `Xoshiro256` | `Xoshiro256Rng` |
| `SplitMix64` | See below |
| `ChaCha<N>` | `ChaChaRng<N>` |
| `ChaCha8` | `ChaCha8Rng` |
| `ChaCha12` | `ChaCha12Rng` |
| `ChaCha20` | `ChaCha20Rng` |
| `System<N>` | `SystemRng<N>` |
| `Mock<I>` | Removed |
| `Read<R>` | `ReadRng<R>` |

`SplitMix64` was removed. For ordinary non-cryptographic generation, use `Xoshiro256Rng`.
Use `SplittableRandom` when recursively creating independent streams with `fork` is part of the application design.

`Mock` has no public 1.0 replacement; `MockRng` is now an internal test utility.

`SystemRng<N>` now requires `N >= 2`.

The old 64-bit seed constructors for Xoshiro and ChaCha are now named `from_seed_u64`;
`from_seed` accepts the generator's native seed:

```rust
use urandom::rng::{ChaCha12Rng, Xoshiro256Rng};

let fast = Xoshiro256Rng::from_seed_u64(42);
let chacha = ChaCha12Rng::from_seed_u64(42);

let fast_native = Xoshiro256Rng::from_seed([1, 2, 3, 4]);
let chacha_native = ChaCha12Rng::from_seed([1, 2, 3, 4, 5, 6, 7, 8]);
```

A 64-bit seed does not make ChaCha output cryptographically unpredictable.
Use `ChaCha12Rng::new()` or `urandom::new()` when unpredictability matters.

### Use the secure root constructor

The root-level `csprng()` helper was renamed to `new()`. The old root-level `new()`, which
constructed a non-cryptographic Xoshiro256 generator, was removed. Code which needs that
generator should select it explicitly:

```rust
let mut secure = urandom::new();
let mut fast = urandom::rng::Xoshiro256Rng::new();
```

### Review changed behavior

- `random::<f32>()` and `random::<f64>()` now return `[0, 1)`, not `[1, 2)`.
- `choose_iter` and `choose_multiple` now perform unbiased integer-based reservoir sampling.
- `partial_shuffle(slice, n)` now returns the selected prefix.
- Bernoulli sampling now uses a strict `sample < p` boundary.
- `Exp::try_new(-0.0)` now returns `ExpError::LambdaTooSmall`.
- Floating-point uniform sampling, `Float01`, normal and exponential sampling, and `LogNormal::from_mean_cv` were corrected.
- `UniformError`, `ExpError`, and `NormalError` are now non-exhaustive; add a wildcard arm when matching them.

### Custom RNGs, state, and features

`Rng` is now sealed, so downstream crates cannot implement it.

`Random<R>` now derives `Debug` from `R` instead of using an opaque `Random(impl Rng)` representation.
ChaCha's implementation deliberately redacts its secret state.

Do not assume serialized 0.2.2 generators or distributions can be restored by 1.0.
The 1.x compatibility guarantee begins with 1.0 and covers supported deterministic generator state across SemVer-compatible releases.
See the [Serde data model guide](serde.md) for the supported generators and backend requirements.

The optional `getrandom` feature now uses `getrandom` 0.3 and is enabled by default.
It gates `urandom::new`, entropy-seeded generators' `new` constructors, `SystemRng`, `getentropy`, and `getentropy_uninit`.
Disable default features when only deterministic construction is needed.

The old `getentropy_raw` link-time integration used without `getrandom` was removed.
Custom system-entropy integrations must use `getrandom`'s custom-backend mechanism.

The `dataview` feature is disabled by default. It provides typed plain-data generation through `dataview::Pod`.

The `serde` feature is available without `std`.
