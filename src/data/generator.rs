use std::num::Wrapping;

/// Represents the deterministic seed used for generating file contents.
#[derive(Clone, Copy, Debug)]
pub struct FileSeed {
    state: Wrapping<u64>,
    delta: Wrapping<u64>,
}

impl FileSeed {
    /// Build a new seed using the file index. This ensures every file gets its own
    /// pseudo-random stream while staying deterministic across runs.
    pub fn new(file_index: u64) -> Self {
        // Mix the index with a pair of large odd constants to avoid collisions.
        let base = Wrapping(0x9E_37_79_B9_7F_4A_7C_15u64)
            * Wrapping(file_index ^ 0xD3_A5_B7_C9_D1_E3_F5_07u64)
            ^ Wrapping(0xC6_A4_A7_93_5B_DB_37_79u64);

        // Ensure the delta is odd so the generator covers the entire 64-bit space.
        let delta = (base ^ Wrapping(0xFF_51_AF_D7_ED_55_8Cu64)).0 | 1;

        Self {
            state: base ^ Wrapping(0x4C_DD_F6_2E_DA_88_47_FFu64),
            delta: Wrapping(delta),
        }
    }

    /// Turn the seed into a generator.
    pub fn into_generator(self) -> PatternGenerator {
        PatternGenerator {
            state: self.state,
            delta: self.delta,
        }
    }
}

/// Reusable buffer that avoids repeated allocations during IO operations.
#[derive(Default)]
pub struct PatternBuffer {
    buf: Vec<u8>,
}

impl PatternBuffer {
    pub fn new(size: usize) -> Self {
        Self { buf: vec![0; size] }
    }

    pub fn ensure_capacity(&mut self, size: usize) {
        if self.buf.len() < size {
            self.buf.resize(size, 0);
        }
    }

    pub fn as_mut(&mut self, len: usize) -> &mut [u8] {
        self.ensure_capacity(len);
        &mut self.buf[..len]
    }

    pub fn capacity(&self) -> usize {
        self.buf.len()
    }
}

/// Lightweight deterministic byte generator.
///
/// Compared with allocating whole-file buffers, this generator only produces
/// the bytes needed for the current chunk.
#[derive(Clone, Debug)]
pub struct PatternGenerator {
    state: Wrapping<u64>,
    delta: Wrapping<u64>,
}

impl PatternGenerator {
    /// Produce bytes into the provided buffer.
    pub fn fill_bytes(&mut self, output: &mut [u8]) {
        let mut offset = 0;
        while offset < output.len() {
            self.state += self.delta;
            // Use a simple bijective mix to spread entropy. The constants come from
            // SplitMix64, which is inexpensive yet has good statistical properties.
            let mut value = self.state;
            value ^= value >> 30;
            value *= Wrapping(0xBF_58_47_83_EB_A9_89_AFu64);
            value ^= value >> 27;
            value *= Wrapping(0x94_D0_49_BA_D5_93_0C_E5u64);
            value ^= value >> 31;

            let block = value.0.to_le_bytes();
            let chunk_len = (output.len() - offset).min(block.len());
            output[offset..offset + chunk_len].copy_from_slice(&block[..chunk_len]);
            offset += chunk_len;

            // Rotate the delta to avoid repeating patterns on byte-aligned requests.
            self.delta = Wrapping(self.delta.0.rotate_left(7) | 1);
        }
    }
}
