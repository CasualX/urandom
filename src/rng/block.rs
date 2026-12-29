use super::*;

pub trait BlockRng {
	type Output: Copy + Default + PartialEq + Pod;

	/// Generates the next block in a byte representation that is identical on little-endian and big-endian targets.
	fn generate(&mut self, random: &mut Self::Output);
	/// Advances the generator state by a large, implementation-defined distance.
	fn jump(&mut self);
}

#[derive(Clone, Debug)]
pub struct BlockRngImpl<T: BlockRng> {
	state: T,
	index: u32,
	random: T::Output,
}

impl<T: BlockRng> BlockRngImpl<T> {
	#[inline]
	pub fn new(state: T) -> BlockRngImpl<T> {
		BlockRngImpl {
			state,
			index: !0,
			random: T::Output::default(),
		}
	}

	#[inline]
	pub fn jump(&mut self) {
		self.state.jump();
		self.index = !0;
	}
}

impl<T: BlockRng> Sealed for BlockRngImpl<T> {}

impl<T: BlockRng> Rng for BlockRngImpl<T> {
	#[inline]
	fn next_u32(&mut self) -> u32 {
		// Generate a new block if there are no more random words
		let mut index = self.index as usize;
		if index > mem::size_of_val(&self.random) - 4 {
			self.state.generate(&mut self.random);
			index = 0;
		}
		// Fetch from the random block
		let random = pod::bytes(&self.random);
		let value = u32::from_le_bytes([random[index + 0], random[index + 1], random[index + 2], random[index + 3]]);
		self.index = (index + 4) as u32;
		value
	}

	#[inline]
	fn next_u64(&mut self) -> u64 {
		// Generate a new block if there are less than two random words
		let mut index = self.index as usize;
		if index > mem::size_of_val(&self.random) - 8 {
			self.state.generate(&mut self.random);
			index = 0;
		}
		// Fetch from the random block
		let random = pod::bytes(&self.random);
		let value = u64::from_le_bytes([
			random[index + 0], random[index + 1], random[index + 2], random[index + 3],
			random[index + 4], random[index + 5], random[index + 6], random[index + 7],
		]);
		self.index = (index + 8) as u32;
		value
	}

	#[inline(never)]
	fn fill_bytes(&mut self, mut buf: &mut [MaybeUninit<u8>]) {
		// Drain the cache before generating more output so consecutive fills stay in stream order.
		let block_size = mem::size_of_val(&self.random);
		let start = self.index as usize;
		if start < block_size {
			let len = buf.len().min(block_size - start);
			buf[..len].write_copy_of_slice(&pod::bytes(&self.random)[start..start + len]);
			self.index += len as u32;
			buf = &mut buf[len..];
		}

		while buf.len() >= block_size {
			self.state.generate(&mut self.random);
			buf[..block_size].write_copy_of_slice(pod::bytes(&self.random));
			buf = &mut buf[block_size..];
		}

		if !buf.is_empty() {
			self.state.generate(&mut self.random);
			buf.write_copy_of_slice(&pod::bytes(&self.random)[..buf.len()]);
			self.index = buf.len() as u32;
		}
	}
}

#[cfg(feature = "serde")]
mod s;
