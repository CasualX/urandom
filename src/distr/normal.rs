use super::*;

/// The [Standard normal distribution](https://en.wikipedia.org/wiki/Normal_distribution#Standard_normal_distribution) `N(0, 1)`.
///
/// This is equivalent to `Normal::new(0.0, 1.0)`, but faster.
///
/// See [`Normal`] for the general normal distribution.
///
/// # Plot
///
/// The following diagram shows the standard normal distribution.
///
/// ![Standard normal distribution](https://raw.githubusercontent.com/rust-random/charts/main/charts/standard_normal.svg)
///
/// # Examples
///
/// ```
/// use urandom::distr::StandardNormal;
///
#[cfg_attr(feature = "getrandom", doc = "let value: f64 = urandom::new().sample(&StandardNormal);")]
#[cfg_attr(not(feature = "getrandom"), doc = "let value: f64 = urandom::seeded(42).sample(&StandardNormal);")]
/// println!("{value}");
/// ```
///
/// # Notes
///
/// Implemented via the ZIGNOR variant[^1] of the Ziggurat method.
///
/// [^1]: Jurgen A. Doornik (2005). [*An Improved Ziggurat Method to Generate Normal Random Samples*](https://www.doornik.com/research/ziggurat.pdf). Nuffield College, Oxford
#[derive(Copy, Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct StandardNormal;

impl Distribution<f32> for StandardNormal {
	#[inline]
	fn sample<R: Rng + ?Sized>(&self, rand: &mut Random<R>) -> f32 {
		let x: f64 = self.sample(rand);
		x as f32
	}
}

impl Distribution<f64> for StandardNormal {
	fn sample<R: Rng + ?Sized>(&self, rand: &mut Random<R>) -> f64 {
		#[inline]
		fn pdf(x: f64) -> f64 {
			(-x * x / 2.0).exp()
		}

		#[inline]
		fn zero_case<R: Rng + ?Sized>(rand: &mut Random<R>, u: f64) -> f64 {
			// compute a random number in the tail by hand

			// strange initial conditions, because the loop is not
			// do-while, so the condition should be true on the first
			// run, they get overwritten anyway (0 < 1, so these are
			// good).
			let mut x = 1.0f64;
			let mut y = 0.0f64;

			while -2.0 * y < x * x {
				let x_: f64 = rand.float01();
				let y_: f64 = rand.float01();

				x = x_.ln() / ziggurat::ZIG_NORM_R;
				y = y_.ln();
			}

			if u < 0.0 {
				x - ziggurat::ZIG_NORM_R
			}
			else {
				ziggurat::ZIG_NORM_R - x
			}
		}

		ziggurat::ziggurat(
			rand,
			true, // this is symmetric
			&ziggurat::ZIG_NORM_X,
			&ziggurat::ZIG_NORM_F,
			pdf,
			zero_case,
		)
	}
}

/// Error type returned from [`Normal`] and [`LogNormal`] constructors.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum NormalError {
	/// The linear-space mean is invalid for the requested log-normal distribution.
	MeanTooSmall,
	/// The scale or other dispersion parameter is invalid or not finite.
	BadVariance,
}

impl fmt::Display for NormalError {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.write_str(match self {
			NormalError::MeanTooSmall => "mean must be positive in log-normal distribution, except for zero mean and zero variation",
			NormalError::BadVariance => "variation parameter is invalid or non-finite in (log)normal distribution",
		})
	}
}

impl core::error::Error for NormalError {}

// Sealed trait, not publicly exported
pub trait NormalImpl<Float>: Sized {
	fn try_new(_1: Float, _2: Float) -> Result<Self, NormalError>;
	fn try_from_mean_cv(_1: Float, _2: Float) -> Result<Self, NormalError>;
	fn from_zscore(&self, zscore: Float) -> Float;
}

/// The [Normal distribution](https://en.wikipedia.org/wiki/Normal_distribution) `N(μ, σ²)`.
///
/// The normal distribution, also known as the Gaussian distribution or bell curve,
/// is a continuous probability distribution with mean `μ` (`mu`) and standard deviation `σ` (`sigma`).
/// It is used to model continuous data that tend to cluster around a mean.
/// The normal distribution is symmetric and characterized by its bell-shaped curve.
///
/// Although the mathematical standard deviation is non-negative, this distribution accepts a signed scale `σ`.
/// Its absolute value is the standard deviation; its sign controls how a shared z-score maps to a sample,
/// which is useful when generating correlated values with [`Normal::from_zscore`].
///
/// See [`StandardNormal`] for an optimised implementation for `μ = 0` and `σ = 1`.
///
/// # Density function
///
/// `f(x) = (1 / sqrt(2π σ²)) * exp(-((x - μ)² / (2σ²)))`
///
/// # Plot
///
/// The following diagram shows the normal distribution with various values of `μ` and `σ`.
/// The blue curve is the [`StandardNormal`] distribution, `N(0, 1)`.
///
/// ![Normal distribution](https://raw.githubusercontent.com/rust-random/charts/main/charts/normal.svg)
///
/// # Examples
///
/// ```
/// use urandom::distr::Normal;
///
/// // mean 2, standard deviation 3
/// let normal = Normal::new(2.0, 3.0);
#[cfg_attr(feature = "getrandom", doc = "let v = urandom::new().sample(&normal);")]
#[cfg_attr(not(feature = "getrandom"), doc = "let v = urandom::seeded(42).sample(&normal);")]
/// println!("{v} is from a N(2, 9) distribution");
/// ```
///
/// # Notes
///
/// Implemented via the ZIGNOR variant[^1] of the Ziggurat method.
///
/// [^1]: Jurgen A. Doornik (2005). [*An Improved Ziggurat Method to Generate Normal Random Samples*](https://www.doornik.com/research/ziggurat.pdf). Nuffield College, Oxford
#[derive(Copy, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Normal<Float> {
	mean: Float,
	std_dev: Float,
}

impl<Float: Copy> Normal<Float> where Self: NormalImpl<Float> {
	/// Constructs, from mean and standard deviation.
	///
	/// Parameters:
	///
	/// - mean (`μ`, unrestricted)
	/// - signed standard-deviation scale (`σ`, must be finite)
	#[inline]
	pub fn try_new(mean: Float, std_dev: Float) -> Result<Normal<Float>, NormalError> {
		NormalImpl::try_new(mean, std_dev)
	}
	/// Constructs, from mean and standard deviation.
	///
	/// Parameters:
	///
	/// - mean (`μ`, unrestricted)
	/// - signed standard-deviation scale (`σ`, must be finite)
	#[track_caller]
	#[inline]
	pub fn new(mean: Float, std_dev: Float) -> Normal<Float> {
		NormalImpl::try_new(mean, std_dev).unwrap()
	}

	/// Constructs, from mean and coefficient of variation.
	///
	/// Parameters:
	///
	/// - mean (`μ`, unrestricted)
	/// - coefficient of variation (`cv = abs(σ / μ)`)
	#[inline]
	pub fn try_from_mean_cv(mean: Float, cv: Float) -> Result<Normal<Float>, NormalError> {
		NormalImpl::try_from_mean_cv(mean, cv)
	}
	/// Constructs, from mean and coefficient of variation.
	///
	/// Parameters:
	///
	/// - mean (`μ`, unrestricted)
	/// - coefficient of variation (`cv = abs(σ / μ)`)
	#[track_caller]
	#[inline]
	pub fn from_mean_cv(mean: Float, cv: Float) -> Normal<Float> {
		NormalImpl::try_from_mean_cv(mean, cv).unwrap()
	}

	/// Returns the mean (`μ`) of the distribution.
	#[inline]
	pub fn mean(&self) -> Float {
		self.mean
	}

	/// Returns the signed standard-deviation scale (`σ`) of the distribution.
	///
	/// Its absolute value is the mathematical standard deviation.
	#[inline]
	pub fn std_dev(&self) -> Float {
		self.std_dev
	}

	/// Sample from a z-score.
	///
	/// This may be useful for generating correlated samples `x1` and `x2` from two different distributions, as follows.
	///
	/// ```
	/// # use urandom::distr::*;
	#[cfg_attr(feature = "getrandom", doc = "let mut rand = urandom::new();")]
	#[cfg_attr(not(feature = "getrandom"), doc = "let mut rand = urandom::seeded(42);")]
	/// let z = rand.sample(&StandardNormal);
	/// let x1 = Normal::new(0.0, 1.0).from_zscore(z);
	/// let x2 = Normal::new(2.0, -3.0).from_zscore(z);
	/// ```
	#[inline]
	pub fn from_zscore(&self, zscore: Float) -> Float {
		NormalImpl::from_zscore(self, zscore)
	}
}

macro_rules! impl_normal {
	($ty:ty) => {
		impl NormalImpl<$ty> for Normal<$ty> {
			#[inline]
			fn try_new(mean: $ty, std_dev: $ty) -> Result<Normal<$ty>, NormalError> {
				if !std_dev.is_finite() {
					return Err(NormalError::BadVariance);
				}
				Ok(Normal { mean, std_dev })
			}

			#[inline]
			fn try_from_mean_cv(mean: $ty, cv: $ty) -> Result<Normal<$ty>, NormalError> {
				if !cv.is_finite() || cv < 0.0 {
					return Err(NormalError::BadVariance);
				}
				Normal::try_new(mean, cv * mean)
			}

			#[inline]
			fn from_zscore(&self, zscore: $ty) -> $ty {
				self.std_dev.mul_add(zscore, self.mean)
			}
		}

		impl Distribution<$ty> for Normal<$ty> {
			fn sample<R: Rng + ?Sized>(&self, rand: &mut Random<R>) -> $ty {
				self.from_zscore(StandardNormal.sample(rand))
			}
		}
	}
}

impl_normal!(f32);
impl_normal!(f64);

/// The [Log-normal distribution](https://en.wikipedia.org/wiki/Log-normal_distribution) `ln N(μ, σ²)`.
///
/// This is the distribution of the random variable `X = exp(Y)` where `Y` is normally distributed with mean `μ` and variance `σ²`.
/// In other words, if `X` is log-normal distributed, then `ln(X)` is `N(μ, σ²)` distributed.
///
/// The scale `σ` may be negative. Its absolute value is the standard deviation of the underlying normal distribution;
/// its sign controls how a shared z-score maps to a sample when using [`LogNormal::from_zscore`].
///
/// # Plot
///
/// The following diagram shows the log-normal distribution with various values of `μ` and `σ`.
///
/// ![Log-normal distribution](https://raw.githubusercontent.com/rust-random/charts/main/charts/log_normal.svg)
///
/// # Examples
///
/// ```
/// use urandom::distr::LogNormal;
///
/// // log-space mean 2, log-space standard deviation 3
/// let log_normal = LogNormal::new(2.0, 3.0);
#[cfg_attr(feature = "getrandom", doc = "let v = urandom::new().sample(&log_normal);")]
#[cfg_attr(not(feature = "getrandom"), doc = "let v = urandom::seeded(42).sample(&log_normal);")]
/// println!("{v} is from an ln N(2, 9) distribution");
/// ```
#[derive(Copy, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct LogNormal<Float> {
	norm: Normal<Float>,
}

impl<Float: Copy> LogNormal<Float> where Self: NormalImpl<Float> {
	/// Constructs, from (log-space) mean and standard deviation.
	///
	/// Parameters are the "standard" log-space measures (these are the mean and standard deviation of the logarithm of samples):
	///
	/// - `mu` (`μ`, unrestricted) is the mean of the underlying distribution
	/// - `sigma` (`σ`, must be finite) is the signed standard-deviation scale of the underlying normal distribution
	#[inline]
	pub fn try_new(mu: Float, sigma: Float) -> Result<LogNormal<Float>, NormalError> {
		NormalImpl::try_new(mu, sigma)
	}
	/// Constructs, from (log-space) mean and standard deviation.
	///
	/// Parameters are the "standard" log-space measures (these are the mean and standard deviation of the logarithm of samples):
	///
	/// - `mu` (`μ`, unrestricted) is the mean of the underlying distribution
	/// - `sigma` (`σ`, must be finite) is the signed standard-deviation scale of the underlying normal distribution
	#[track_caller]
	#[inline]
	pub fn new(mu: Float, sigma: Float) -> LogNormal<Float> {
		NormalImpl::try_new(mu, sigma).unwrap()
	}

	/// Constructs, from (linear-space) mean and coefficient of variation.
	///
	/// Parameters are linear-space measures:
	///
	/// - mean (`μ > 0`) is the (real) mean of the distribution
	/// - coefficient of variation (`cv = σ / μ`, requiring `cv ≥ 0`) is a standardized measure of dispersion
	///
	/// As a special exception, `μ = 0, cv = 0` is allowed and produces the degenerate distribution whose samples are all zero.
	#[inline]
	pub fn try_from_mean_cv(mean: Float, cv: Float) -> Result<LogNormal<Float>, NormalError> {
		NormalImpl::try_from_mean_cv(mean, cv)
	}
	/// Constructs, from (linear-space) mean and coefficient of variation.
	///
	/// Parameters are linear-space measures:
	///
	/// - mean (`μ > 0`) is the (real) mean of the distribution
	/// - coefficient of variation (`cv = σ / μ`, requiring `cv ≥ 0`) is a standardized measure of dispersion
	///
	/// As a special exception, `μ = 0, cv = 0` is allowed and produces the degenerate distribution whose samples are all zero.
	#[track_caller]
	#[inline]
	pub fn from_mean_cv(mean: Float, cv: Float) -> LogNormal<Float> {
		NormalImpl::try_from_mean_cv(mean, cv).unwrap()
	}

	/// Sample from a z-score.
	///
	/// This may be useful for generating correlated samples `x1` and `x2` from two different distributions, as follows.
	///
	/// ```
	/// # use urandom::distr::{LogNormal, StandardNormal};
	#[cfg_attr(feature = "getrandom", doc = "let mut rand = urandom::new();")]
	#[cfg_attr(not(feature = "getrandom"), doc = "let mut rand = urandom::seeded(42);")]
	/// let z = rand.sample(&StandardNormal);
	/// let x1 = LogNormal::from_mean_cv(3.0, 1.0).from_zscore(z);
	/// let x2 = LogNormal::from_mean_cv(2.0, 4.0).from_zscore(z);
	/// ```
	#[inline]
	pub fn from_zscore(&self, zscore: Float) -> Float {
		NormalImpl::from_zscore(self, zscore)
	}
}

macro_rules! impl_log_normal {
	($ty:ty) => {
		impl NormalImpl<$ty> for LogNormal<$ty> {
			#[inline]
			fn try_new(mu: $ty, sigma: $ty) -> Result<LogNormal<$ty>, NormalError> {
				let norm = Normal::try_new(mu, sigma)?;
				Ok(LogNormal { norm })
			}

			#[inline]
			fn try_from_mean_cv(mean: $ty, cv: $ty) -> Result<LogNormal<$ty>, NormalError> {
				if !cv.is_finite() || cv < 0.0 {
					return Err(NormalError::BadVariance);
				}
				if mean == 0.0 && cv == 0.0 {
					let mu = mean.ln();
					let norm = Normal::try_new(mu, 0.0)?;
					return Ok(LogNormal { norm });
				}
				if !(mean > 0.0) {
					return Err(NormalError::MeanTooSmall);
				}

				// Using X ~ lognormal(μ, σ), CV² = Var(X) / E(X)²
				// E(X) = exp(μ + σ² / 2) = exp(μ) × exp(σ² / 2)
				// Var(X) = exp(2μ + σ²)(exp(σ²) - 1) = E(X)² × (exp(σ²) - 1)
				// but Var(X) = (CV × E(X))² so CV² = exp(σ²) - 1
				// thus σ² = log(CV² + 1)
				// and μ = log(E(X)) - σ² / 2
				let sigma2 = if cv >= 1.0 / <$ty>::EPSILON {
					// The +1 is negligible here, and squaring CV could overflow.
					2.0 * cv.ln()
				}
				else {
					(cv * cv).ln_1p()
				};
				let mu = mean.ln() - 0.5 * sigma2;
				// If CV² underflows, σ equals CV to working precision.
				let sigma = if sigma2 < <$ty>::MIN_POSITIVE { cv.abs() } else { sigma2.sqrt() };
				Self::try_new(mu, sigma)
			}

			#[inline]
			fn from_zscore(&self, zscore: $ty) -> $ty {
				self.norm.from_zscore(zscore).exp()
			}
		}

		impl Distribution<$ty> for LogNormal<$ty> {
			fn sample<R: Rng + ?Sized>(&self, rand: &mut Random<R>) -> $ty {
				self.norm.sample(rand).exp()
			}
		}
	}
}

impl_log_normal!(f32);
impl_log_normal!(f64);

#[cfg(feature = "getrandom")]
#[cfg(test)]
mod tests;
