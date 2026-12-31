// SPDX-License-Identifier: LGPL-3.0-or-later
//! Apple Lossless bit fields and adaptive Rice decoding.
//! Rust adaptation on 2026-12-31 of decode_scalar and rice_decompress in
//! FFmpeg n9.1 libavcodec/alac.c.
//! Copyright (c) 2005 David Hammerton.
//! The original licence is LGPL-2.1-or-later.
//! Compare Apple's ALAC ag_dec.c for zero runs and the sign offset.

use super::{
    Config,
    invalid,
};
use std::io;

/// What:
/// An MSB-first bit position over an immutable packet.
/// Why:
/// The separately stored low sample bytes can be read later using
/// a copy of this cursor,
/// without copying the compressed audio.
/// In TypeScript,
/// `type Bits = { packet: Uint8Array, position: number }`.
#[derive(Clone, Copy)]
pub(super) struct Bits<'a> {
    data: &'a [u8],
    at: usize,
    end: usize,
}

impl<'a> Bits<'a> {
    pub(super) fn new(data: &'a [u8]) -> io::Result<Self> {
        let end = data
            .len()
            .checked_mul(u8::BITS as usize)
            .ok_or_else(|| return invalid("ALAC packet length overflows bit positions"))?;
        return Ok(Self {
            data,
            at: 0,
            end,
        });
    }

    /// Consume a checked bit range,
    /// including large blocks of saved low bytes.
    #[inline]
    pub(super) fn skip(
        &mut self,
        count: usize,
    ) -> io::Result<()> {
        if count > self.end - self.at {
            return Err(invalid("ALAC packet ends inside a field"));
        }
        self.at += count;
        return Ok(());
    }

    /// Data stream elements can ask to start at the next whole byte.
    pub(super) fn align(&mut self) -> io::Result<()> {
        return self.skip(self.at.wrapping_neg() & (u8::BITS as usize - 1));
    }

    /// What:
    /// Restore a mono channel's separately stored low bytes in one pass.
    /// Why:
    /// 24-bit streams such as seek.alac.m4a put an unaligned byte
    /// before the residuals for every sample.
    /// All share the same bit offset.
    /// The overlapping two-byte windows permit vectorized loads and shifts.
    /// In TypeScript,
    /// `out[i] = out[i] << 8 | readByte(bits, offset + i * 8)`.
    pub(super) fn restore_bytes(
        &self,
        samples: &mut [i32],
    ) -> io::Result<()> {
        // Decoding the following residuals guarantees the extra lookahead byte.
        let bytes = self.data[self.at / u8::BITS as usize..]
            .get(..=samples.len())
            .ok_or_else(|| return invalid("Truncated ALAC low bytes"))?;
        let shift = u8::BITS - (self.at % u8::BITS as usize) as u32;
        for (sample, &pair) in samples.iter_mut().zip(bytes.array_windows::<2>()) {
            let byte = (u16::from_be_bytes(pair) >> shift) as u8;
            *sample = (*sample << u8::BITS) | i32::from(byte);
        }
        return Ok(());
    }

    /// What:
    /// Place upcoming bits at the high end of one 64-bit register.
    /// Why:
    /// Even the longest escape needs only nine prefix bits and
    /// 32 payload bits.
    /// The final load pads in a local array and skip
    /// still rejects any field that would consume those padding bits.
    /// In TypeScript,
    /// `return readBigUint64BE(start) << bitOffset`.
    #[inline(always)]
    fn window(&self) -> u64 {
        let bytes = &self.data[self.at / u8::BITS as usize..];
        let word = if let Some(chunk) = bytes.first_chunk() {
            u64::from_be_bytes(*chunk)
        } else {
            let mut padded = [0; size_of::<u64>()];
            padded[..bytes.len()].copy_from_slice(bytes);
            u64::from_be_bytes(padded)
        };
        return word << (self.at % u8::BITS as usize);
    }

    /// All callers request one through 32 bits from a validated header.
    #[inline(always)]
    pub(super) fn take(
        &mut self,
        width: u32,
    ) -> io::Result<u32> {
        let value = self.window() >> (u64::BITS - width);
        self.skip(width as usize)?;
        return Ok(value as u32);
    }

    /// Read one signed sample,
    /// preserving its two's complement representation.
    pub(super) fn signed(
        &mut self,
        width: u32,
    ) -> io::Result<i32> {
        let shift = u32::BITS - width;
        return Ok(((self.take(width)? << shift) as i32) >> shift);
    }

    /// What:
    /// Decode one unsigned ALAC Rice value.
    /// Why:
    /// A prefix of nine ones switches to a literal.
    /// Otherwise the
    /// quotient uses a divisor of 2^k - 1.
    /// A zero suffix occupies just
    /// k - 1 bits,
    /// so the following field retains the bit we looked ahead at.
    /// In TypeScript,
    /// `value = prefix * (2 ** k - 1) + Math.max(0, suffix - 1)`.
    #[inline(always)]
    fn scalar(
        &mut self,
        k: u32,
        literal: u32,
    ) -> io::Result<u32> {
        const ESCAPE: u32 = 9;
        let window = self.window();
        let prefix = window.leading_ones();
        if prefix >= ESCAPE {
            self.skip((ESCAPE + literal) as usize)?;
            return Ok(((window << ESCAPE) >> (u64::BITS - literal)) as u32);
        }
        // Width k is at most 23 for a u32 history, and at most 8 for a run.
        let suffix = ((window << (prefix + 1)) >> (u64::BITS - k)) as u32;
        let consumed = prefix + k + u32::from(suffix > 1);
        self.skip(consumed as usize)?;
        return Ok((prefix << k) - prefix + suffix.saturating_sub(1));
    }

    /// Read one channel of prediction errors,
    /// reporting whether any are nonzero.
    /// An entirely silent difference channel needs no predictor pass.
    pub(super) fn residuals(
        &mut self,
        config: &Config,
        multiplier: u32,
        width: u32,
        samples: &mut [i32],
    ) -> io::Result<bool> {
        // FFmpeg rice_decompress and Apple's aglib.h use a nine-bit history fraction.
        const FRACTION: u32 = 9;
        const ZERO_THRESHOLD: u32 = 1 << (FRACTION - 2);
        const MAX_MEAN: u32 = u16::MAX as u32;
        let mut history = config.initial_history;
        let mut bias = 0;
        let mut remaining = samples;
        let mut nonzero = 0;
        while let Some((sample, tail)) = remaining.split_first_mut() {
            // Adding three ensures that the minimum Rice width is one.
            let k = ((history >> FRACTION) + 3).ilog2().min(config.rice_limit);
            let value = self.scalar(k, width)?.wrapping_add(bias);
            nonzero |= value;
            // The low bit is the sign. Odd codes represent negative errors.
            *sample = ((value >> 1) as i32) ^ -((value & 1) as i32);
            bias = 0;
            remaining = tail;
            if value > MAX_MEAN {
                history = MAX_MEAN;
            } else {
                // History arithmetic is unsigned 32-bit even on wider hosts.
                let decay = history.wrapping_mul(multiplier) >> FRACTION;
                history = history.wrapping_add(value * multiplier).wrapping_sub(decay);
            }
            if history < ZERO_THRESHOLD && !remaining.is_empty() {
                // Apple's lead(0) is 32. This also handles zero initial history.
                let run_width = history.leading_zeros() - 24 + ((history + 16) >> 6);
                let zeros = self.scalar(run_width.min(config.rice_limit), u16::BITS)?;
                let Some((run, rest)) = remaining.split_at_mut_checked(zeros as usize) else {
                    return Err(invalid("ALAC zero run exceeds the channel frame count"));
                };
                run.fill(0);
                remaining = rest;
                // A maximal run can be followed by another run, including zero.
                bias = u32::from(zeros < MAX_MEAN);
                history = 0;
            }
        }
        return Ok(nonzero != 0);
    }
}
