// Copyright (c) 2026 StayBlue
// SPDX-License-Identifier: MIT

//! Reading the fields of a bitstream,
//! most significant bit first.

use crate::Error;

/// Reads fields from a slice of bytes,
/// the most significant bit of each
/// byte first,
/// and fails with [`Error::Truncated`] rather than read past
/// its end.
#[derive(Clone, Debug)]
pub struct BitReader<'a> {
    data: &'a [u8],
    /// The bits read.
    position: usize,
    /// The bit after the last it reads.
    end: usize,
}

impl<'a> BitReader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self {
            data,
            position: 0,
            end: 8 * data.len(),
        }
    }

    /// A reader of the bits `bits` of `data`,
    /// from the first,
    /// counted from
    /// the start of the slice;
    /// none of them past its end.
    pub fn bits(data: &'a [u8], bits: std::ops::Range<usize>) -> Self {
        let end = bits.end.min(8 * data.len());
        Self {
            data,
            position: bits.start.min(end),
            end,
        }
    }

    /// The bits read,
    /// from the start of the slice.
    pub fn position(&self) -> usize {
        self.position
    }

    /// The bits not yet read.
    pub fn remaining(&self) -> usize {
        self.end - self.position
    }

    /// Reads a field of `bits` bits,
    /// at most 32,
    /// as an unsigned integer.
    pub fn read(&mut self, bits: u32) -> Result<u32, Error> {
        debug_assert!(bits <= 32, "a field of {bits} bits");
        let bits = bits as usize;
        if bits > self.remaining() {
            return Err(Error::Truncated);
        }
        // At most 5 bytes: 7 bits before the field and 32 in it.
        let first = self.position / 8;
        let end = (self.position + bits).div_ceil(8);
        let loaded =
            (self.data[first..end].iter()).fold(0u64, |word, &byte| (word << 8) | u64::from(byte));
        let shift = 8 * (end - first) - self.position % 8 - bits;
        self.position += bits;
        Ok(((loaded >> shift) & ((1 << bits) - 1)) as u32)
    }

    /// Reads a field of one bit.
    pub fn read_bool(&mut self) -> Result<bool, Error> {
        Ok(self.read(1)? == 1)
    }

    /// Skips `bits` bits.
    pub fn skip(&mut self, bits: usize) -> Result<(), Error> {
        if bits > self.remaining() {
            return Err(Error::Truncated);
        }
        self.position += bits;
        Ok(())
    }

    /// Skips to the next byte boundary,
    /// counted from the start of the slice,
    /// unless the position is on one:
    /// `byte_alignment()`.
    pub fn byte_align(&mut self) {
        self.position = self.position.next_multiple_of(8).min(self.end);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_range_of_bits_ends_where_it_says() {
        let data = [0b1011_0011, 0b0101_1100];
        let mut r = BitReader::bits(&data, 3..10);
        assert_eq!(r.remaining(), 7);
        assert_eq!(r.read(7), Ok(0b100_1101));
        assert_eq!(r.read(1), Err(Error::Truncated));
        assert_eq!(BitReader::bits(&data, 12..40).remaining(), 4);
    }

    #[test]
    fn reads_fields_across_bytes_most_significant_bit_first() {
        let mut r = BitReader::new(&[0b1011_0011, 0b0101_1100, 0xFF, 0x00, 0x12, 0x34]);
        assert_eq!(r.read(1), Ok(1));
        assert_eq!(r.read(3), Ok(0b011));
        assert_eq!(r.read(6), Ok(0b00_1101));
        assert_eq!(r.remaining(), 38);
        assert_eq!(r.read(0), Ok(0));
        assert_eq!(r.read(32), Ok(0b0111_0011_1111_1100_0000_0000_0100_1000));
        assert_eq!(r.remaining(), 6);
        assert_eq!(r.read(7), Err(Error::Truncated));
        assert_eq!(r.remaining(), 6);
        assert_eq!(r.read(6), Ok(0b110100));
        assert_eq!(r.remaining(), 0);
        assert_eq!(r.read(1), Err(Error::Truncated));
        assert_eq!(r.read(0), Ok(0));
    }

    #[test]
    fn aligns_to_bytes_from_the_start() {
        let mut r = BitReader::new(&[0xAB, 0xCD]);
        r.byte_align();
        assert_eq!(r.remaining(), 16);
        r.skip(3).unwrap();
        r.byte_align();
        assert_eq!(r.read(8), Ok(0xCD));
        r.byte_align();
        assert_eq!(r.remaining(), 0);
        assert_eq!(r.skip(1), Err(Error::Truncated));
    }
}
