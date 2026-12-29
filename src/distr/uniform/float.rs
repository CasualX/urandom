use super::*;

/// The [uniform distribution](https://en.wikipedia.org/wiki/Continuous_uniform_distribution) over floating-point types.
///
/// Inclusive and exclusive ranges use the same scale-and-add calculation.
/// Equal and reversed bounds are accepted. Rounding can produce either endpoint,
/// even for an exclusive range. If strict bounds matter, check the result after
/// any further arithmetic.
///
/// # Validation
///
/// Both bounds and their difference `high - low` should be finite. Even finite
/// bounds can overflow on subtraction, as in `-f64::MAX..f64::MAX`.
///
/// If either bound or the difference is non-finite, [`Uniform::try_new`] and
/// [`Uniform::try_new_inclusive`] return [`UniformError::NonFinite`].
/// [`Uniform::new`] and [`Uniform::new_inclusive`] may panic or produce a sampler
/// that returns non-finite values.
#[derive(Copy, Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UniformFloat<T> {
	low: T,
	scale: T,
}

impl SampleUniform for f32 {
	type Sampler = UniformFloat<f32>;
}

impl UniformSampler<f32> for UniformFloat<f32> {
	#[inline]
	fn new(low: f32, high: f32) -> UniformFloat<f32> {
		let scale = high - low;
		UniformFloat { low, scale }
	}

	#[inline]
	fn try_new(low: f32, high: f32) -> Result<UniformFloat<f32>, UniformError> {
		let scale = high - low;
		if !(low.is_finite() && scale.is_finite()) {
			return Err(UniformError::NonFinite);
		}
		Ok(UniformFloat { low, scale })
	}

	#[inline]
	fn new_inclusive(low: f32, high: f32) -> UniformFloat<f32> {
		Self::new(low, high)
	}

	#[inline]
	fn try_new_inclusive(low: f32, high: f32) -> Result<UniformFloat<f32>, UniformError> {
		Self::try_new(low, high)
	}
}

impl Distribution<f32> for UniformFloat<f32> {
	#[inline]
	fn sample<R: Rng + ?Sized>(&self, rand: &mut Random<R>) -> f32 {
		// Plain multiply and add to improve consistency across targets
		(rand.next_f32() - 1.0) * self.scale + self.low
	}
}

impl SampleUniform for f64 {
	type Sampler = UniformFloat<f64>;
}

impl UniformSampler<f64> for UniformFloat<f64> {
	#[inline]
	fn new(low: f64, high: f64) -> UniformFloat<f64> {
		let scale = high - low;
		UniformFloat { low, scale }
	}

	#[inline]
	fn try_new(low: f64, high: f64) -> Result<UniformFloat<f64>, UniformError> {
		let scale = high - low;
		if !(low.is_finite() && scale.is_finite()) {
			return Err(UniformError::NonFinite);
		}
		Ok(UniformFloat { low, scale })
	}

	#[inline]
	fn new_inclusive(low: f64, high: f64) -> UniformFloat<f64> {
		Self::new(low, high)
	}

	#[inline]
	fn try_new_inclusive(low: f64, high: f64) -> Result<UniformFloat<f64>, UniformError> {
		Self::try_new(low, high)
	}
}

impl Distribution<f64> for UniformFloat<f64> {
	#[inline]
	fn sample<R: Rng + ?Sized>(&self, rand: &mut Random<R>) -> f64 {
		// Plain multiply and add to improve consistency across targets
		(rand.next_f64() - 1.0) * self.scale + self.low
	}
}
