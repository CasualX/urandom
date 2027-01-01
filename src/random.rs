use core::{mem, ops};
use super::*;

/// Rich interface for consuming random number generators.
#[derive(Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
#[repr(transparent)]
pub struct Random<R: ?Sized> {
	rng: R,
}

impl<R: ?Sized> ops::Deref for Random<R> {
	type Target = R;

	#[inline]
	fn deref(&self) -> &R {
		&self.rng
	}
}

impl<R: ?Sized> ops::DerefMut for Random<R> {
	#[inline]
	fn deref_mut(&mut self) -> &mut R {
		&mut self.rng
	}
}

impl<R> From<R> for Random<R> {
	#[inline]
	fn from(rng: R) -> Random<R> {
		Random { rng }
	}
}

impl<R: Rng + ?Sized> Random<R> {
	/// Fills the destination buffer with uniform random bytes from the Rng.
	///
	/// The underlying Rng may implement this as efficiently as possible.
	///
	/// # Examples
	///
	/// ```
	#[cfg_attr(feature = "getrandom", doc = "let mut rand = urandom::new();")]
	#[cfg_attr(not(feature = "getrandom"), doc = "let mut rand = urandom::seeded(42);")]
	/// let mut data = [0u8; 32];
	/// let data = rand.fill_bytes(&mut data);
	/// assert_ne!(data, [0u8; 32]);
	/// ```
	#[inline]
	pub fn fill_bytes<'a>(&mut self, buf: &'a mut [u8]) -> &'a mut [u8] {
		rng::util::fill_bytes(&mut self.rng, buf)
	}

	/// Fills the destination buffer with uniform random bytes from the Rng.
	///
	/// The underlying Rng may implement this as efficiently as possible.
	///
	/// # Examples
	///
	/// ```
	/// use std::mem::MaybeUninit;
	///
	#[cfg_attr(feature = "getrandom", doc = "let mut rand = urandom::new();")]
	#[cfg_attr(not(feature = "getrandom"), doc = "let mut rand = urandom::seeded(42);")]
	/// let mut data = [MaybeUninit::<u8>::uninit(); 32];
	/// let data = rand.fill_bytes_uninit(&mut data);
	/// assert_ne!(data, [0u8; 32]);
	/// ```
	#[inline]
	pub fn fill_bytes_uninit<'a>(&mut self, buf: &'a mut [mem::MaybeUninit<u8>]) -> &'a mut [u8] {
		rng::util::fill_bytes_uninit(&mut self.rng, buf)
	}

	/// Generates an array of uniform random bytes from the Rng.
	///
	/// The underlying Rng may implement this as efficiently as possible.
	///
	/// # Examples
	///
	/// ```
	#[cfg_attr(feature = "getrandom", doc = "let mut rand = urandom::new();")]
	#[cfg_attr(not(feature = "getrandom"), doc = "let mut rand = urandom::seeded(42);")]
	/// let value = rand.random_bytes::<32>();
	/// assert_ne!(value, [0u8; 32]);
	/// ```
	#[inline]
	pub fn random_bytes<const N: usize>(&mut self) -> [u8; N] {
		rng::util::random_bytes(&mut self.rng)
	}

	/// Returns a clone of the current generator, then advances `self` by one jump.
	///
	/// Repeated calls produce deterministic, widely separated streams suitable for independent parallel computations.
	///
	/// # Warning
	///
	/// Only call `split` on the original generator.
	/// Splitting a returned generator can produce duplicate random streams.
	/// Use [`Random::fork`] when generators need to split recursively.
	///
	/// # Examples
	///
	/// ```
	#[cfg_attr(feature = "getrandom", doc = "let mut rand = urandom::new();")]
	#[cfg_attr(not(feature = "getrandom"), doc = "let mut rand = urandom::seeded(42);")]
	/// for _ in 0..10 {
	/// 	parallel_computation(rand.split());
	/// }
	/// # fn parallel_computation(_: urandom::Random<impl urandom::Rng>) {}
	/// ```
	#[inline]
	pub fn split(&mut self) -> Self where R: rng::JumpRng + Clone {
		let cur = self.clone();
		self.rng.jump();
		return cur;
	}

	/// Consumes this generator and returns two deterministically derived descendants.
	///
	/// The underlying generator decides how to derive its descendant states.
	/// This operation may be applied recursively to either returned generator.
	///
	/// # Examples
	///
	/// ```
	/// let rand = urandom::seeded(42);
	/// let (mut left, mut right) = rand.fork();
	///
	/// assert_ne!(left.random::<u64>(), right.random::<u64>());
	/// ```
	#[inline]
	pub fn fork(self) -> (Self, Self) where R: rng::ForkRng + Sized {
		let (left, right) = self.rng.fork();
		(Random::from(left), Random::from(right))
	}

	/// Returns a sample from the [`StandardUniform`](distr::StandardUniform) distribution.
	///
	/// # Examples
	///
	/// ```
	#[cfg_attr(feature = "getrandom", doc = "let int: i8 = urandom::new().random();")]
	#[cfg_attr(not(feature = "getrandom"), doc = "let int: i8 = urandom::seeded(42).random();")]
	/// ```
	#[inline]
	pub fn random<T>(&mut self) -> T where distr::StandardUniform: Distribution<T> {
		distr::StandardUniform.sample(self)
	}

	/// Fills the given slice with samples from the [`StandardUniform`](distr::StandardUniform) distribution.
	///
	/// Because of its generic nature no optimizations are applied and all values are sampled individually.
	///
	/// # Examples
	///
	/// ```
	#[cfg_attr(feature = "getrandom", doc = "let mut rand = urandom::new();")]
	#[cfg_attr(not(feature = "getrandom"), doc = "let mut rand = urandom::seeded(42);")]
	/// let mut data = [false; 32];
	/// rand.fill(&mut data);
	/// ```
	#[inline]
	pub fn fill<T>(&mut self, buf: &mut [T]) where distr::StandardUniform: Distribution<T> {
		let distr = distr::StandardUniform;
		for elem in buf {
			*elem = distr.sample(self);
		}
	}

	/// Returns a sample from the [`Uniform`](distr::Uniform) distribution for the given interval.
	///
	/// For `f32` and `f64`, rounding can produce either endpoint even for an exclusive range.
	/// See [`UniformFloat`](distr::UniformFloat) for details.
	///
	/// # Panics
	///
	/// Panics if the interval cannot be converted to a [`Uniform`](distr::Uniform) sampler.
	/// For floating-point ranges this currently includes any non-finite bound or
	/// non-finite difference `high - low`.
	///
	/// # Examples
	///
	/// ```
	#[cfg_attr(feature = "getrandom", doc = "let eyes = urandom::new().uniform(1..=6);")]
	#[cfg_attr(not(feature = "getrandom"), doc = "let eyes = urandom::seeded(42).uniform(1..=6);")]
	/// assert!(eyes >= 1 && eyes <= 6);
	/// ```
	///
	/// If more than one sample from a specific interval is desired, it is more efficient to reuse the uniform sampler.
	///
	/// ```
	#[cfg_attr(feature = "getrandom", doc = "let mut rand = urandom::new();")]
	#[cfg_attr(not(feature = "getrandom"), doc = "let mut rand = urandom::seeded(42);")]
	/// let distr = urandom::distr::Uniform::try_from(0..100).unwrap();
	///
	/// loop {
	/// 	let value = rand.sample(&distr);
	/// 	assert!(value >= 0 && value < 100);
	/// 	if value == 0 {
	/// 		break;
	/// 	}
	/// }
	/// ```
	#[track_caller]
	#[inline]
	pub fn uniform<T: distr::SampleUniform, I>(&mut self, interval: I) -> T where distr::Uniform<T>: TryFrom<I, Error = distr::UniformError> {
		distr::Uniform::<T>::try_from(interval).unwrap().sample(self)
	}

	/// Returns a random float in the open `(0.0, 1.0)` interval.
	///
	/// This is a high quality uniform random float without bias in the low bits of the mantissa using the [`Float01`](distr::Float01) distribution.
	#[inline]
	pub fn float01(&mut self) -> f64 {
		distr::Float01.sample(self)
	}

	/// Returns a sample from the given distribution.
	///
	/// See the [`distr`] documentation for a list of available distributions.
	#[inline]
	pub fn sample<T, D: Distribution<T>>(&mut self, distr: D) -> T {
		distr.sample(self)
	}

	/// Returns an iterator of samples from the given distribution.
	///
	/// See the [`distr`] documentation for a list of available distributions.
	#[inline]
	pub fn samples<T, D: Distribution<T>>(&mut self, distr: D) -> distr::Samples<'_, R, D, T> {
		distr::Samples::new(self, distr)
	}

	/// Returns `true` with probability `p`.
	///
	/// This is known as the [`Bernoulli`](distr::Bernoulli) distribution.
	///
	/// # Precision
	///
	/// - For `p >= 1.0`, the resulting distribution will always generate `true`.
	/// - For `p <= 0.0`, the resulting distribution will always generate `false`.
	/// - For `p.is_nan()`, the resulting distribution will always generate `false`.
	#[inline]
	pub fn chance(&mut self, p: f64) -> bool {
		distr::Bernoulli::new(p).sample(self)
	}

	/// Flips a coin.
	///
	/// Returns `true` when heads and `false` when tails with 50% probability for either result.
	///
	/// Simply an alias for `rand.random::<bool>()` but describes the intent of the caller.
	#[inline]
	pub fn coin_flip(&mut self) -> bool {
		self.random()
	}

	/// Returns `true` with probability `numerator / denominator`.
	///
	/// For example, `chance_ratio(2, 3)` has a two-in-three chance of returning `true`.
	/// If `numerator` is zero, this always returns `false`; if both arguments are equal, this always returns `true`.
	///
	/// # Panics
	///
	/// Panics if `numerator` is negative, `denominator` is not positive, or `numerator > denominator`.
	///
	/// # Examples
	///
	/// ```
	#[cfg_attr(feature = "getrandom", doc = "let mut rand = urandom::new();")]
	#[cfg_attr(not(feature = "getrandom"), doc = "let mut rand = urandom::seeded(42);")]
	/// assert!(!rand.chance_ratio(0, 3));
	/// assert!(rand.chance_ratio(3, 3));
	/// ```
	#[track_caller]
	#[inline]
	pub fn chance_ratio<T>(&mut self, numerator: T, denominator: T) -> bool where
		T: Default + PartialOrd + distr::SampleUniform<Sampler = distr::UniformInt<T>>,
	{
		let zero = T::default();
		assert!(zero < denominator && zero <= numerator && numerator <= denominator);
		self.uniform(zero..denominator) < numerator
	}

	/// Returns a random sample from the collection.
	///
	/// Returns `None` if and only if the collection is empty.
	///
	/// This method uses `Iterator::size_hint` for optimisation.
	/// With an accurate hint and where `Iterator::nth` is a constant-time operation this method can offer `O(1)` performance.
	///
	/// For slices, prefer [`choose`](Random::choose) which guarantees `O(1)` performance.
	///
	/// # Examples
	///
	/// Sample a random fizz, buzz or fizzbuzz number up to 100:
	///
	/// ```
	/// fn is_fizzbuzz(n: &i32) -> bool {
	/// 	n % 3 == 0 || n % 5 == 0
	/// }
	///
	#[cfg_attr(feature = "getrandom", doc = "let mut rand = urandom::new();")]
	#[cfg_attr(not(feature = "getrandom"), doc = "let mut rand = urandom::seeded(42);")]
	/// let fizzbuzz = rand.choose_iter((0..100).filter(is_fizzbuzz)).unwrap();
	/// assert!(fizzbuzz % 3 == 0 || fizzbuzz % 5 == 0);
	/// ```
	///
	/// Pick a random emoji:
	///
	/// ```
	#[cfg_attr(feature = "getrandom", doc = "let mood = urandom::new().choose_iter(\"😀😎😐😕😠😢\".chars()).unwrap();")]
	#[cfg_attr(not(feature = "getrandom"), doc = "let mood = urandom::seeded(42).choose_iter(\"😀😎😐😕😠😢\".chars()).unwrap();")]
	/// println!("I am {mood}!");
	/// ```
	pub fn choose_iter<I: IntoIterator>(&mut self, collection: I) -> Option<I::Item> {
		let mut iter = collection.into_iter();

		// Take a short cut for collections with known length
		let (len, upper) = iter.size_hint();
		if upper == Some(len) {
			let index = usize::min(len, self.index(len));
			return iter.nth(index);
		}

		// Reservoir sampling optimized
		let mut result = None;
		for (i, item) in iter.enumerate() {
			if self.index(i + 1) == 0 {
				result = Some(item);
			}
		}
		result
	}

	/// Collect random samples from an iterator into the buffer.
	///
	/// The iterator is always exhausted, even when the buffer is already filled.
	/// This allows every item yielded by the iterator to participate in the random selection.
	///
	/// Although the elements are selected randomly, the order of elements in the buffer is neither stable nor fully random.
	/// If random ordering is desired, shuffle the result.
	///
	/// Returns the number of elements added to the buffer.
	/// This equals the length of the buffer unless the iterator yields insufficient
	/// elements, in which case it equals the number of yielded elements.
	///
	/// Complexity is `O(n)` where `n` is the size of the collection.
	pub fn choose_multiple<I: IntoIterator>(&mut self, collection: I, buf: &mut [I::Item]) -> usize {
		let amount = buf.len();
		let mut len = 0;

		for (i, elem) in collection.into_iter().enumerate() {
			if len < amount {
				buf[len] = elem;
				len += 1;
			}
			else {
				let k = self.index(i + 1);
				if let Some(slot) = buf.get_mut(k) {
					*slot = elem;
				}
			}
		}

		len
	}

	/// Returns a random usize in the `[0, len)` interval.
	///
	/// If the `len` is zero an arbitrary value is returned directly from the Rng.
	/// When used with indexing the bounds check should fail. Do not assume this value is inbounds.
	///
	/// # Examples
	///
	/// ```
	#[cfg_attr(feature = "getrandom", doc = "let mut rand = urandom::new();")]
	#[cfg_attr(not(feature = "getrandom"), doc = "let mut rand = urandom::seeded(42);")]
	/// for len in 1..12345 {
	/// 	let index = rand.index(len);
	/// 	assert!(index < len, "len:{len} index:{index} was not inbounds");
	/// }
	/// ```
	pub fn index(&mut self, len: usize) -> usize {
		distr::UniformInt::constant(0, len).sample(self)
	}

	/// Returns a shared reference to one random element of the slice, or `None` if the slice is empty.
	#[inline]
	pub fn choose<'a, T>(&mut self, slice: &'a [T]) -> Option<&'a T> {
		let index = self.index(slice.len());
		slice.get(index)
	}

	/// Returns a unique reference to one random element of the slice, or `None` if the slice is empty.
	#[inline]
	pub fn choose_mut<'a, T>(&mut self, slice: &'a mut [T]) -> Option<&'a mut T> {
		let index = self.index(slice.len());
		slice.get_mut(index)
	}

	/// Returns a shared reference to one element of the slice, selected in proportion to its weight.
	///
	/// The weight function receives elements in index order.
	/// See [`weighted_index`](Random::weighted_index) for how weights and `total` determine the result.
	///
	/// With floating-point weights, rounding can cause this method to return
	/// `None` even when `total` equals the sum of the positive weights.
	///
	/// # Examples
	///
	/// ```
	#[cfg_attr(feature = "getrandom", doc = "let mut rand = urandom::new();")]
	#[cfg_attr(not(feature = "getrandom"), doc = "let mut rand = urandom::seeded(42);")]
	/// let loot = [("potion", 7u32), ("sword", 2), ("shield", 1)];
	/// let item = rand.choose_weighted(&loot, 10, |item| item.1).unwrap();
	/// assert!(loot.contains(item));
	/// ```
	pub fn choose_weighted<'a, T, W, F: FnMut(&T) -> W>(&mut self, slice: &'a [T], total: W, mut f: F) -> Option<&'a T> where
		W: Copy + Default + PartialOrd + ops::SubAssign + distr::SampleUniform
	{
		let index = self.weighted_index(slice.len(), total, |index| f(&slice[index]))?;
		slice.get(index)
	}

	/// Returns an index from `[0, len)`, selected in proportion to its weight.
	///
	/// `total` defines the upper bound of the sample space. A value is sampled
	/// from the [`Uniform`](distr::Uniform) distribution between `T::default()`
	/// and `total`, then the weights are subtracted in index order until the
	/// sampled index is found. `T::default()` is treated as zero.
	///
	/// The weight function is called in index order and stops as soon as an index
	/// is selected. Weights which are not strictly greater than `T::default()` are
	/// skipped. For floating-point weights this also skips `NaN`.
	///
	/// Returns `None` if `total` is not strictly greater than zero, if the uniform
	/// sampler cannot be constructed, or if the sampled value falls in the unused
	/// remainder when the positive weights sum to less than `total`.
	///
	/// If the positive weights sum to more than `total`, earlier indices take
	/// priority. For example, with `total = 10`, integer weights `[7, 5, 2]`
	/// give the same selection probabilities as `[7, 3, 0]`.
	///
	/// With floating-point weights, rounding during sampling or subtraction can
	/// leave the sampled value unassigned even when `total` equals the sum of the
	/// positive weights. In that case this method returns `None`. To guarantee a
	/// selection, use nonnegative integer weights with a positive `total` equal to their sum.
	///
	/// # Examples
	///
	/// ```
	#[cfg_attr(feature = "getrandom", doc = "let mut rand = urandom::new();")]
	#[cfg_attr(not(feature = "getrandom"), doc = "let mut rand = urandom::seeded(42);")]
	/// let weights = [1u32, 2, 7];
	/// let index = rand.weighted_index(weights.len(), 10, |index| weights[index]).unwrap();
	/// assert!(index < weights.len());
	/// ```
	pub fn weighted_index<T, F: FnMut(usize) -> T>(&mut self, len: usize, total: T, mut f: F) -> Option<usize> where
		T: Copy + Default + PartialOrd + ops::SubAssign + distr::SampleUniform
	{
		let zero = T::default();
		if total > zero {
			let mut sample = distr::Uniform::try_new(zero, total).ok()?.sample(self);

			for index in 0..len {
				let weight = f(index);
				if !(weight > zero) {
					continue;
				}
				if sample < weight {
					return Some(index);
				}
				sample -= weight;
			}
		}
		None
	}

	/// Standard [Fisher–Yates](https://en.wikipedia.org/wiki/Fisher%E2%80%93Yates_shuffle) shuffle.
	///
	/// # Examples
	///
	/// ```
	#[cfg_attr(feature = "getrandom", doc = "let mut rand = urandom::new();")]
	#[cfg_attr(not(feature = "getrandom"), doc = "let mut rand = urandom::seeded(42);")]
	/// let mut array = [1, 2, 3, 4, 5];
	/// println!("Unshuffled: {array:?}");
	/// rand.shuffle(&mut array);
	/// println!("Shuffled:   {array:?}");
	/// ```
	#[inline]
	pub fn shuffle<T>(&mut self, slice: &mut [T]) {
		let mut len = slice.len();
		while len > 1 {
			let k = self.index(len);
			slice.swap(k, len - 1);
			len -= 1;
		}
	}

	/// Randomly selects up to `n` elements without replacement and moves them
	/// to the start of the slice in shuffled order.
	///
	/// Returns the selected prefix of length `n.min(slice.len())`. The remaining
	/// elements may also be reordered. If `n >= slice.len()`, the whole slice is
	/// shuffled and returned.
	#[inline]
	pub fn partial_shuffle<'a, T>(&mut self, slice: &'a mut [T], n: usize) -> &'a mut [T] {
		let len = slice.len();
		let n = n.min(len);

		for i in 0..n {
			let k = i + self.index(len - i);
			slice.swap(i, k);
		}

		&mut slice[..n]
	}
}

//----------------------------------------------------------------

#[cfg(test)]
mod tests;
