use super::*;

/// Uniform distribution of floats in the open interval `(0, 1)`.
///
/// Use `Float01` when you need accurate probabilities for rare events.
/// The spacing between possible values decreases toward zero, preserving
/// relative precision. [`Random::chance`] uses `Float01` for `f64` probabilities.
///
/// For example, an event with probability `1e-8` should occur about once in
/// 100 million trials. With [`StandardUniform`] on `f32`, only zero falls below
/// this threshold, so the event would occur about once in 8.4 million trials.
///
/// ```
/// use urandom::distr::Float01;
///
/// let mut rand = urandom::seeded(42);
/// let rare_event = rand.sample::<f32, _>(Float01) < 1e-8;
/// ```
///
/// # Algorithm
///
/// In a uniform sample, half the values fall in `[1/2, 1)`, a quarter in
/// `[1/4, 1/2)`, an eighth in `[1/8, 1/4)`, and so on. Each interval
/// corresponds to a single floating-point exponent.
///
/// Counting the zeros before the first one in a stream of random bits gives
/// exactly these probabilities. After `k` zeros, the exponent is `-1 - k`.
/// A uniformly random mantissa then selects a value within that interval.
///
/// # Precision
///
/// | Sample type | Mantissa bits | Zero count bits | Minimum |
/// | --- | ---: | ---: | ---: |
/// | `f32`[^1] | 23 | 41 | `2^-65` |
/// | `f32`[^2] | 23 | 73 | `2^-74` |
/// | `f64` | 52 | 76 | `2^-77` |
///
/// [^1]: When [`Rng::prefer_u64`] returns `true`, the zero count uses 41 independent bits.
///     For values below `2^-41`, it extends into the 23 mantissa bits and can reach 64.
///
/// [^2]: When [`Rng::prefer_u64`] returns `false`, the zero count uses up to 73 independent bits.
#[derive(Copy, Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Float01;

impl Distribution<f32> for Float01 {
	#[inline]
	fn sample<R: Rng + ?Sized>(&self, rand: &mut Random<R>) -> f32 {
		if rand.prefer_u64() {
			// 64 bits ought to be enough for everyone :)
			let bits = rand.next_u64();
			let exp = 126 - bits.trailing_zeros();
			f32::from_bits((exp << 23) | (bits >> 41) as u32)
		}
		else {
			let bits = rand.next_u32();
			let mut zeros = bits.trailing_zeros();
			if zeros >= 9 {
				zeros = 9 + rand.next_u64().leading_zeros();
			}
			f32::from_bits(((126 - zeros) << 23) | (bits >> 9))
		}
	}
}

impl Distribution<f64> for Float01 {
	#[inline]
	fn sample<R: Rng + ?Sized>(&self, rand: &mut Random<R>) -> f64 {
		let bits = rand.next_u64();
		let mut zeros = bits.trailing_zeros();
		if zeros >= 12 {
			zeros = 12 + rand.next_u64().leading_zeros();
		}
		f64::from_bits(((1022 - zeros as u64) << 52) | (bits >> 12))
	}
}

#[cfg(feature = "getrandom")]
#[test]
fn test_yolo() {
	for float in crate::new().samples(Float01).take(10000) {
		let bits = f32::to_bits(float);
		assert!(float > 0.0 && float < 1.0, "float({float}) bits({bits:#x})");
	}
}

#[test]
fn test_edges() {
	let mut rand = crate::rng::MockRng::slice(&[0, 0, !0, 0, 0, !0]);
	assert_eq!(rand.sample::<f32, _>(Float01), f32::from_bits((127 - 74) << 23));
	assert_eq!(rand.sample::<f32, _>(Float01), 1.0f32.next_down());
	assert_eq!(rand.float01(), f64::from_bits((1023 - 77) << 52));
	assert_eq!(rand.float01(), 1.0f64.next_down());
}
