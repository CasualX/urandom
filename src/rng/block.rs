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

	#[inline]
	fn next_word<const N: usize>(&mut self) -> [u8; N] {
		let size = mem::size_of::<T::Output>();
		let index = self.index as usize;
		if index <= size - N {
			self.index = (index + N) as u32;
			return pod::bytes(&self.random)[index..index + N].try_into().unwrap();
		}
		// Only a word straddling two buffers needs to splice bytes together.
		if index < size {
			return util::random_bytes(self);
		}
		self.state.generate(&mut self.random);
		self.index = N as u32;
		pod::bytes(&self.random)[..N].try_into().unwrap()
	}
}

impl<T: BlockRng> Sealed for BlockRngImpl<T> {}

impl<T: BlockRng> Rng for BlockRngImpl<T> {
	#[inline]
	fn next_u32(&mut self) -> u32 {
		u32::from_le_bytes(self.next_word())
	}

	#[inline]
	fn next_u64(&mut self) -> u64 {
		u64::from_le_bytes(self.next_word())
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
