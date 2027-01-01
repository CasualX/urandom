use super::*;

pub trait BlockRng: Sized {
	type Output: Copy + Default + PartialEq + Pod;

	/// Generates the next block in a byte representation that is identical on little-endian and big-endian targets.
	fn generate(&mut self, random: &mut Self::Output);

	/// Account for unread bytes and return the state and byte offset of the next draw.
	fn position(&self, buffered: u32) -> (Self, u32);

	/// Advance to the beginning of the next stream.
	fn jump(&mut self);
}

#[derive(Clone, Debug)]
pub struct BlockRngImpl<T: BlockRng> {
	state: T,
	index: u32,
	random: T::Output,
}

impl<T: BlockRng> BlockRngImpl<T> {
	/// Resume from the state and byte offset returned by `position`.
	#[inline]
	pub fn new(state: T, offset: u32) -> BlockRngImpl<T> {
		let mut rng = BlockRngImpl {
			state,
			index: !0,
			random: T::Output::default(),
		};
		rng.reset_buffer(offset);
		rng
	}

	/// Return the position of the next byte independently of the buffer size.
	#[allow(dead_code)] // Used by serde impls
	#[inline]
	pub fn position(&self) -> (T, u32) {
		self.state.position(self.buffered())
	}

	#[inline]
	pub fn jump(&mut self) {
		self.state.jump();
		self.reset_buffer(0);
	}

	/// Returns the number of unread bytes left in the buffer.
	#[inline]
	pub fn buffered(&self) -> u32 {
		(mem::size_of::<T::Output>() as u32).saturating_sub(self.index)
	}

	/// Discard cached output and resume at a byte offset from the current state.
	#[inline]
	pub fn reset_buffer(&mut self, offset: u32) {
		if offset == 0 {
			self.index = !0;
		}
		else {
			self.state.generate(&mut self.random);
			self.index = offset;
		}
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
			let mut word = MaybeUninit::<[u8; N]>::uninit();
			self.fill_bytes_slow(word.as_mut());
			// SAFETY: fill_bytes_slow initializes every byte of the word.
			return unsafe { word.assume_init() };
		}
		self.state.generate(&mut self.random);
		self.index = N as u32;
		pod::bytes(&self.random)[..N].try_into().unwrap()
	}

	#[inline]
	pub fn next_u32(&mut self) -> u32 {
		u32::from_le_bytes(self.next_word())
	}

	#[inline]
	pub fn next_u64(&mut self) -> u64 {
		u64::from_le_bytes(self.next_word())
	}

	// Inline cached copies so fixed-size fills can use a constant-length copy.
	#[inline]
	pub fn fill_bytes(&mut self, buf: &mut [MaybeUninit<u8>]) {
		let start = self.index as usize;
		if let Some(src) = pod::bytes(&self.random).get(start..).and_then(|s| s.get(..buf.len())) {
			buf.write_copy_of_slice(src);
			self.index += buf.len() as u32;
		}
		else {
			self.fill_bytes_slow(buf);
		}
	}

	#[inline(never)]
	fn fill_bytes_slow(&mut self, mut buf: &mut [MaybeUninit<u8>]) {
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
