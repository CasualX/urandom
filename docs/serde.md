# Serde data model

The optional `serde` feature serializes generator and distribution state.
It is available in `no_std` environments and does not require allocation.

## Quick overview

Urandom uses Serde's native data model.
Correct serialization depends on the backend support:

| Value | Representation | Backend requirement |
|---|---|---|
| Integer state | Native Serde integer | Support for wide integers if used |
| Floating-point state | Native Serde floating-point values | Support for infinities and NaNs if present |
| Xoshiro256 state | Fixed structs containing integer state | Support unsigned 64-bit integers exactly |
| SplittableRandom state | Fixed structs containing integer state | Support unsigned 64-bit integers exactly |
| ChaCha state | A named newtype wrapping a struct with `rounds`, `state` and `index` | Newtypes, structs and fixed sequences |

## Distributions

Distribution parameters and sampler state use ordinary Rust integer and
floating-point types, which are passed directly to Serde's data model.

Consequently, backend limitations apply directly. Examples include unsupported
wide integers, rejection of non-finite floats, loss of floating-point precision
in a text representation, or a numeric range imposed by another ecosystem.
Whether such values round-trip is a property of the backend.

A deserializer may accept inputs that a distribution constructed with valid
parameters would never serialize. Deserialization of malformed or otherwise
invalid distribution states is not guaranteed. Future releases may introduce
additional validation and reject previously accepted invalid states.

### Uniform integers

`UniformInt<T>` and `Uniform<T>` for integer types store the inclusive bounds
`low` and `high`. For example, both `10..20` and `10..=19` serialize to
`{"low":10,"high":19}` in JSON. Deserialization rejects reversed bounds.

For `usize` and `isize`, the interval survives a change in pointer width if
both bounds fit the destination type. A full 32-bit interval remains the
same interval on a 64-bit target, though the sample sequence can differ.

## Generator state

Serde can save and restore the state of the publicly documented deterministic generators:
`Xoshiro256Rng`, `SplittableRandom`, `ChaCha8Rng`, `ChaCha12Rng`, and `ChaCha20Rng`.

### ChaCha

`ChaCha8Rng`, `ChaCha12Rng`, and `ChaCha20Rng` expose distinct newtype names to
Serde. Each wraps a struct with three fields. For example, after reading eight
bytes from `ChaCha12Rng::from_seed_u64(42)`, the JSON snapshot is

```json
{"rounds": 12, "state": [42, 0, 42, 0, 42, 0, 42, 0, 1, 0, 0, 0], "index": 8}
```

`rounds` identifies the variant even in formats that discard the newtype name.
`state` is the ChaCha block state, a fixed array of 12 `u32` words.

| Word indices | Contents |
|---|---|
| 0–7 | Seed in the order supplied to `from_seed` |
| 8–9 | Block counter, low word first |
| 10–11 | Stream identifier, low word first |

`index` counts bytes from the start of the indicated block. Serialization
always writes an index from 0 to 63. Deserialization accepts any `u32` index
and advances the counter by one block for every 64 bytes, wrapping at 2⁶⁴.
For example, block 1 with index 100 is equivalent to block 2 with index 36.
The position is independent of how many blocks the generator buffers.

Deserialization rejects a missing or mismatched round count.
Snapshots from alpha.1 through alpha.4 use older formats
and cannot be restored directly.

Serialized ChaCha state contains the secret seed.
Anyone who obtains it can reproduce the stream. It must be protected
with the same care as the original seed.

## Compatibility policy

Urandom's [reproducibility policy](../readme.md#reproducibility-policy) covers
the serialized state of the [generators listed above](#generator-state).
State written by one release remains readable by SemVer-compatible releases
and resumes the same stream at the saved position, provided the Serde backend
itself round-trips the data model.

Snapshots do not include a schema version; compatibility follows the policy above.

## `serde_json`

The Serde tests currently use `serde_json`. Its text serializer and deserializer
preserve the full `i128` and `u128` ranges, although other JSON implementations
may reject these values or lose precision. Without the `arbitrary_precision`
feature, integer values below `i64::MIN` or above `u64::MAX` cannot pass through
`serde_json::Value`.

`serde_json` serializes NaN and positive or negative infinity as `null`.
Deserializing that output into a floating-point field fails, so non-finite
values do not round-trip.
