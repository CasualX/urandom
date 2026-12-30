use super::*;

impl<const N: usize> serde::Serialize for ChaChaState<N> {
	fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
		[
			self.seed[0], self.seed[1], self.seed[2], self.seed[3],
			self.seed[4], self.seed[5], self.seed[6], self.seed[7],
			self.counter[0], self.counter[1], self.stream[0], self.stream[1],
		].serialize(serializer)
	}
}

impl<'de, const N: usize> serde::Deserialize<'de> for ChaChaState<N> {
	fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
		let [seed @ .., c0, c1, s0, s1] = <[u32; 12]>::deserialize(deserializer)?;
		Ok(ChaChaState { seed, counter: [c0, c1], stream: [s0, s1] })
	}
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Snapshot<const N: usize> {
	rounds: u32,
	state: ChaChaState<N>,
	index: u32,
}

// Preserve the variant name for formats that support newtypes. The rounds
// field also identifies the variant in formats such as JSON.
#[derive(serde::Serialize, serde::Deserialize)]
struct ChaCha8Rng<T>(T);

#[derive(serde::Serialize, serde::Deserialize)]
struct ChaCha12Rng<T>(T);

#[derive(serde::Serialize, serde::Deserialize)]
struct ChaCha20Rng<T>(T);

impl<const N: usize> serde::Serialize for ChaChaRng<N>
where
	Self: SecureRng,
{
	fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
		let (state, index) = self.inner.position();
		let snapshot = Snapshot { rounds: N as u32, state, index };
		match N {
			8 => ChaCha8Rng(snapshot).serialize(serializer),
			12 => ChaCha12Rng(snapshot).serialize(serializer),
			20 => ChaCha20Rng(snapshot).serialize(serializer),
			_ => unreachable!(),
		}
	}
}

impl<'de, const N: usize> serde::Deserialize<'de> for ChaChaRng<N>
where
	Self: SecureRng,
{
	fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
		let Snapshot { rounds, state, index }: Snapshot<N> = match N {
			8 => ChaCha8Rng::deserialize(deserializer)?.0,
			12 => ChaCha12Rng::deserialize(deserializer)?.0,
			20 => ChaCha20Rng::deserialize(deserializer)?.0,
			_ => unreachable!(),
		};
		if rounds != N as u32 {
			return Err(serde::de::Error::custom(format_args!("expected {N} ChaCha rounds, found {rounds}")));
		}
		// Carry whole blocks into the counter before rebuilding the buffer.
		let state = state.add_counter(u64::from(index / BLOCK_BYTES));
		Ok(ChaChaRng { inner: BlockRngImpl::new(state, index % BLOCK_BYTES) })
	}
}
