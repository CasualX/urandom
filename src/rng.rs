//! Random number generators.
//!
//! Choosing a generator
//! --------------------
//!
#![cfg_attr(feature = "getrandom", doc = "* Use [`crate::new`] for general application use, including security-sensitive randomness. It uses [`ChaCha12Rng`].")]
//! * Use [`crate::seeded`] when reproducibility is required and cryptographic unpredictability is not. It uses [`Xoshiro256Rng`].
//! * Use [`Xoshiro256Rng`] directly for fast non-cryptographic randomness or when its concrete type is needed.
//! * Use [`SplittableRandom`] for workloads that recursively divide into independently owned random streams.
#![cfg_attr(feature = "getrandom", doc = "* Use [`SystemRng`] only when values should come directly from the operating system entropy source.")]
//! * Use [`ChaChaRng`] directly when a specific ChaCha security margin is required.
//!
#![cfg_attr(feature = "getrandom", doc = "If there is no specific reason to select a concrete generator, start with [`crate::new`].")]
#![cfg_attr(not(feature = "getrandom"), doc = "If reproducibility is required, start with [`crate::seeded`].")]
//!
//! Reproducibility guarantee
//! -------------------------
//!
//! Only generators publicly documented in this module are part of the stable API.
//! For deterministic generators, this includes the random stream.
//!
//! Across SemVer-compatible releases, each such generator produces identical output on supported targets
//! given the same explicit seed or state and the same sequence of [`Rng`], [`JumpRng`], and [`ForkRng`] calls and arguments.
//! The generator algorithm, seed expansion, and behavior of those calls will not be changed, including for performance improvements.
//!
//! The exact call sequence is part of the input to this guarantee. For example, replacing one [`Rng::next_u64`]
//! call with two [`Rng::next_u32`] calls can change the stream, even if both request 64 bits in total.
//!
//! With the `serde` feature, the guarantee also covers serialized generator state. State written by one release
//! remains readable by SemVer-compatible releases, and restoring it continues the same stream at the saved position.
//!
#![cfg_attr(feature = "getrandom", doc = "This guarantee also applies to the root-level [`crate::new`] and [`crate::seeded`] constructors:")]
#![cfg_attr(not(feature = "getrandom"), doc = "This guarantee also applies to the root-level [`crate::seeded`] constructor:")]
//! their generator choice and initialization behavior remain stable across SemVer-compatible releases.
//!
//! Pseudorandom number generators
//! -------------------------------
//!
//! These are fast pseudorandom number generators suitable for ordinary, non-cryptographic applications.
//!
//! * [`Xoshiro256Rng`]:
//!
//!   See the [PRNG shootout](http://prng.di.unimi.it/) for background and analysis.
//!
//! * [`SplittableRandom`]:
//!
//!   A fast generator designed to create large deterministic trees of forked streams.
//!
//! Cryptographically secure generators
//! -----------------------------------
//!
//! These generators are suitable for cryptographic applications.
//!
//! * [`ChaChaRng`]:
//!
//!   Daniel J. Bernstein's ChaCha adapted as a deterministic random number generator.

#![cfg_attr(feature = "getrandom", doc = r#"

* [`SystemRng`] (requires `getrandom` feature):

Reads randomness directly from the system entropy source.

For performance, this generator fetches entropy in blocks of `N` 32-bit words.
Larger values of `N` reduce how often the system entropy source must be called.
"#)]

#![cfg_attr(feature = "std", doc = r#"

Other generators
----------------

* [`ReadRng`] (requires `std` feature):

  Reads bytes from any source implementing [`std::io::Read`], such as a file or device.
"#)]

// RNG implementations may use unsafe code where required
#![allow(unsafe_code)]

use core::{mem, ptr, slice};
use core::mem::MaybeUninit;

use crate::Random;

pub(crate) mod util;

mod pod;
use pod::Pod;

mod sealed;
use sealed::Sealed;

/// Random number generator interface.
///
/// This trait is sealed and cannot be implemented outside this crate.
///
/// Publicly documented deterministic generators follow the module-level
/// [reproducibility guarantee](crate::rng#reproducibility-guarantee).
pub trait Rng: Sealed {
	/// Returns `true` if the generator naturally produces 64 bits per step.
	///
	/// Use this hint when choosing between algorithms based on [`Rng::next_u32`]
	/// and [`Rng::next_u64`]. For example, [`Float01`](crate::distr::Float01)
	/// uses the extra bits to sample an `f32` in a single draw.
	///
	/// The preference is fixed for each generator and querying it does not
	/// advance the random stream.
	///
	/// # Examples
	///
	/// ```
	/// use urandom::{Rng, rng::ChaCha12Rng};
	///
	/// assert!(urandom::seeded(42).prefer_u64());
	/// assert!(!ChaCha12Rng::from_seed_u64(42).prefer_u64());
	/// ```
	fn prefer_u64(&self) -> bool;

	/// Returns the next `u32` in the sequence.
	fn next_u32(&mut self) -> u32;

	/// Returns the next `u64` in the sequence.
	fn next_u64(&mut self) -> u64;

	/// Returns a uniform random `f32` in the half-open interval `[1.0, 2.0)`.
	///
	/// Because only 23 bits are needed to construct an `f32` in this range,
	/// implementations may override this method to provide a more efficient implementation.
	///
	/// The default implementation uses bits from [`Rng::next_u32`].
	#[inline]
	fn next_f32(&mut self) -> f32 {
		util::rng_f32(self.next_u32())
	}

	/// Returns a uniform random `f64` in the half-open interval `[1.0, 2.0)`.
	///
	/// Because only 52 bits are needed to construct an `f64` in this range,
	/// implementations may override this method to provide a more efficient implementation.
	///
	/// The default implementation uses bits from [`Rng::next_u64`].
	#[inline]
	fn next_f64(&mut self) -> f64 {
		util::rng_f64(self.next_u64())
	}

	/// Fills every element of `buf` with random data.
	///
	/// On return, every element of `buf` is initialized.
	///
	/// Implementations must produce identical output on little-endian and big-endian targets.
	fn fill_bytes(&mut self, buf: &mut [MaybeUninit<u8>]);
}

/// A generator that can jump ahead or select another stream.
///
/// [`Random::split`] uses this operation to distribute streams from a single coordinator.
pub trait JumpRng: Rng {
	/// Advances the generator to the next stream or by a large, implementation-defined distance.
	fn jump(&mut self);
}

/// A generator that can recursively divide into two deterministic streams.
///
/// [`Random::fork`] allows either descendant to fork again.
pub trait ForkRng: Rng {
	/// Consumes this generator and returns two deterministically derived descendants.
	fn fork(self) -> (Self, Self) where Self: Sized;
}

/// Marker trait for random number generators suitable for cryptographic use.
///
/// This marker describes the algorithm, not how a particular instance was initialized.
/// A manually seeded generator cannot provide more unpredictability than its seed;
/// cryptographic use requires a secret seed with sufficient entropy.
pub trait SecureRng: Rng {}

//----------------------------------------------------------------
// Random number generators

mod splittable;
pub use self::splittable::SplittableRandom;

mod xoshiro256;
pub use self::xoshiro256::Xoshiro256Rng;

mod wyrand;
#[doc(hidden)] // Not intended to be used publicly, but unfortunately cannot be fully removed at this time
pub use self::wyrand::WyrandRng;

#[cfg(test)]
mod mock;
#[cfg(test)]
pub(crate) use self::mock::MockRng;

cfg_select! {
	feature = "std" => {
		mod read;
		pub use self::read::ReadRng;
	}
	_ => {}
}

mod chacha;
pub use self::chacha::{ChaChaRng, ChaCha8Rng, ChaCha12Rng, ChaCha20Rng};

#[cfg(feature = "getrandom")]
mod system;
#[cfg(feature = "getrandom")]
pub use self::system::SystemRng;

#[cfg(feature = "getrandom")]
mod entropy;
#[cfg(feature = "getrandom")]
pub use self::entropy::{getentropy, getentropy_uninit};

mod block;
use self::block::{BlockRng, BlockRngImpl};

//----------------------------------------------------------------

#[cfg(test)]
mod tests;
