// Copyright (c) 2026 StayBlue
// SPDX-License-Identifier: MIT

//! The CRC-16 of ISO/IEC 11172-3 (clause 2.4.3.1,
//! figure A.9),
//! which
//! ISO/IEC 13818-7 takes for the `crc_check` of ADTS (clause 8.1.3.2.2),
//! the CRC-10 of `bs_sbr_crc_bits` (ISO/IEC 14496-3,
//! 4.5.2.8.1),
//! and the
//! CRC-8 of `height_info_crc_check` (ISO/IEC 14496-3,
//! 4.5.1.3.1.1).

/// `G(X) = X^16 + X^15 + X^2 + 1`,
/// without the implicit X^16 term.
const GENERATOR: u16 = 0x8005;

/// The shift register's initial state,
/// `1111 1111 1111 1111`.
pub const INITIAL: u16 = 0xFFFF;

/// Clocks `bytes` through the figure A.9 shift register,
/// most significant bit
/// of each byte first,
/// starting from the all-ones state.
/// The result is
/// `b15..b0`,
/// transmitted highest order first (`rpchof`).
pub fn crc16(bytes: impl IntoIterator<Item = u8>) -> u16 {
    update(INITIAL, bytes)
}

/// Clocks `bytes` through the figure A.9 shift register from the state
/// `register`,
/// and returns the state after them;
/// a CRC of bytes that arrive
/// in parts is the state after the last part.
pub fn update(register: u16, bytes: impl IntoIterator<Item = u8>) -> u16 {
    update_bits(
        register,
        bytes
            .into_iter()
            .flat_map(|byte| (0..8).rev().map(move |shift| (byte >> shift) & 1 == 1)),
    )
}

/// Clocks `bits` through the figure A.9 shift register from the state
/// `register`,
/// one at a time,
/// and returns the state after them:
/// for fields
/// that do not fill whole bytes.
pub fn update_bits(mut register: u16, bits: impl IntoIterator<Item = bool>) -> u16 {
    for bit in bits {
        let feedback = u16::from(bit) ^ (register >> 15);
        register <<= 1;
        if feedback == 1 {
            register ^= GENERATOR;
        }
    }
    register
}

/// `G10(x) = x^10 + x^9 + x^5 + x^4 + x + 1`,
/// without the x^10 term.
const GENERATOR_10: u16 = 0b10_0011_0011;

/// The CRC-10 of `bs_sbr_crc_bits` over `bits`,
/// from a register of zero
/// (ISO/IEC 14496-3,
/// 4.5.2.8.1),
/// its bits clocked as those of the CRC-16.
pub fn crc10(bits: impl IntoIterator<Item = bool>) -> u16 {
    let mut register = 0u16;
    for bit in bits {
        let feedback = u16::from(bit) ^ (register >> 9);
        register = (register << 1) & 0x3FF;
        if feedback == 1 {
            register ^= GENERATOR_10;
        }
    }
    register
}

/// `G(X) = X^8 + X^2 + X + 1`,
/// without the X^8 term.
const GENERATOR_8: u8 = 0b0000_0111;

/// The CRC-8 of `height_info_crc_check` over `bytes`,
/// from the all-ones
/// state (ISO/IEC 14496-3,
/// 4.5.1.3.1.1),
/// their bits clocked most
/// significant first as those of the CRC-16.
//
// Spec reading: the CRC is "generated as described in 7.3.4.6. of ISO/IEC
// 23003-1", which is not among this decoder's sources. ISO/IEC 14496-3 gives
// its polynomial, its initial state and the bits it protects, and transmits
// it `rpchof`, the remainder's coefficients highest order first, as of the
// CRC-16 of ADTS; the register is taken as that of the CRC-16, from the
// initial state and without a final inversion, which neither standard
// states.
pub fn crc8(bytes: impl IntoIterator<Item = u8>) -> u8 {
    let bits = (bytes.into_iter())
        .flat_map(|byte| (0..8).rev().map(move |shift| (byte >> shift) & 1 == 1));
    let mut register = 0xFFu8;
    for bit in bits {
        let feedback = u8::from(bit) ^ (register >> 7);
        register <<= 1;
        if feedback == 1 {
            register ^= GENERATOR_8;
        }
    }
    register
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_input_leaves_the_initial_state() {
        assert_eq!(crc16([]), 0xFFFF);
    }

    /// This parameter set (poly 0x8005,
    /// init 0xFFFF,
    /// unreflected,
    /// no final
    /// XOR) is catalogued generically as CRC-16/CMS,
    /// whose published check
    /// value over ASCII "123456789" is 0xAEE7.
    #[test]
    fn matches_the_catalogued_check_value() {
        assert_eq!(crc16(*b"123456789"), 0xAEE7);
    }

    /// From the all-zero state this is catalogued as CRC-16/UMTS (or
    /// CRC-16/BUYPASS),
    /// whose check value is 0xFEE8;
    /// a CRC of bytes in parts
    /// is that of the whole.
    #[test]
    fn updates_in_parts_from_any_state() {
        assert_eq!(update(0, *b"123456789"), 0xFEE8);
        assert_eq!(update(update(0, *b"1234"), *b"56789"), 0xFEE8);
    }

    /// Clocked by hand through figure A.9 from the all-ones state:
    /// a 1
    /// matches b15 and only shifts,
    /// giving 0xFFFE;
    /// a 0 differs from it and
    /// shifts with the feedback into b0,
    /// b2 and b15,
    /// giving 0xFFFE ^ 0x8005;
    /// and from zero,
    /// a 1 sets those three bits.
    #[test]
    fn single_bits_follow_the_register() {
        assert_eq!(update_bits(INITIAL, [true]), 0xFFFE);
        assert_eq!(update_bits(INITIAL, [false]), 0x7FFB);
        assert_eq!(update_bits(0, [true]), 0x8005);
        // Then a 1 against b15 of 0x8005, 1: a shift alone.
        assert_eq!(update_bits(0, [true, true]), 0x000A);
    }

    #[test]
    fn bits_are_the_bytes_most_significant_first() {
        let bits = b"123456789"
            .iter()
            .flat_map(|&byte| (0..8).rev().map(move |shift| (byte >> shift) & 1 == 1));
        assert_eq!(update_bits(INITIAL, bits), 0xAEE7);
        // A string that ends within a byte: 0x31 then the three bits 101.
        let partial = update_bits(crc16([0x31]), [true, false, true]);
        assert_eq!(
            partial,
            update_bits(
                INITIAL,
                [
                    false, false, true, true, false, false, false, true, true, false, true
                ]
            )
        );
    }

    #[test]
    fn crc10_divides_by_its_generator() {
        // The register after a message followed by its CRC is zero, and
        // the CRC of the generator's own bits, x^10 included, is zero.
        let message = [true, false, true, true, false, false, true];
        let crc = crc10(message);
        let check = (0..10).rev().map(|i| (crc >> i) & 1 == 1);
        assert_eq!(crc10(message.into_iter().chain(check)), 0);
        let generator = (0..11)
            .rev()
            .map(|i| (((1 << 10) | GENERATOR_10) >> i) & 1 == 1);
        assert_eq!(crc10(generator), 0);
        assert_eq!(crc10([true]), GENERATOR_10);
    }

    #[test]
    fn crc8_divides_by_its_generator() {
        assert_eq!(crc8([]), 0xFF);
        // Ones against the all-ones state only shift: 0xFF leaves zero.
        assert_eq!(crc8([0xFF]), 0);
        // From zero, this parameter set (poly 0x07, unreflected, no final
        // XOR) is catalogued as CRC-8/SMBUS, whose check value over ASCII
        // "123456789" is 0xF4.
        assert_eq!(crc8([0xFF].into_iter().chain(*b"123456789")), 0xF4);
        // The register after a message followed by its CRC is zero.
        let message = [0xAC, 0b0101_1000];
        let crc = crc8(message);
        assert_eq!(crc8(message.into_iter().chain([crc])), 0);
    }
}
