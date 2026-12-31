// Copyright (c) 2026 StayBlue
// SPDX-License-Identifier: MIT

//! The sampling frequencies coded by their index,
//! and those whose tables
//! decode a stream at any other.

/// The sampling frequencies in Hz by `sampling_frequency_index` (Table 35),
/// with the 7350 Hz that ISO/IEC 14496-3 adds at 0xc (Table 1.22).
const FREQUENCIES: [u32; 13] = [
    96_000, 88_200, 64_000, 48_000, 44_100, 32_000, 24_000, 22_050, 16_000, 12_000, 11_025, 8_000,
    7_350,
];

/// The sampling frequency of an MPEG-2 `sampling_frequency_index` (Table
/// 35),
/// which reserves the indexes from 0xc up.
pub fn mpeg2(index: u32) -> Option<u32> {
    FREQUENCIES[..12].get(index as usize).copied()
}

/// The sampling frequency of an MPEG-4 `samplingFrequencyIndex` (ISO/IEC
/// 14496-3,
/// Table 1.22),
/// which reserves 0xd and 0xe;
/// the escape value 0xf
/// has none.
pub fn mpeg4(index: u32) -> Option<u32> {
    FREQUENCIES.get(index as usize).copied()
}

/// A sampling frequency that the standards give tables for,
/// such as those
/// of the scalefactor bands (Tables 45 to 57):
/// those with a
/// `sampling_frequency_index` of Table 35.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SamplingFrequency {
    Hz96000,
    Hz88200,
    Hz64000,
    Hz48000,
    Hz44100,
    Hz32000,
    Hz24000,
    Hz22050,
    Hz16000,
    Hz12000,
    Hz11025,
    Hz8000,
}

#[cfg_attr(not(feature = "unstable"), allow(dead_code))]
impl SamplingFrequency {
    /// The frequency whose tables decode a stream at `hz` (Table 38,
    /// which
    /// ISO/IEC 14496-3 repeats as Table 4.87):
    /// `hz` itself where it has
    /// tables,
    /// and otherwise the one whose range holds it.
    /// The 7350 Hz of
    /// ISO/IEC 14496-3's index 0xc takes those of 8000 Hz.
    pub fn for_rate(hz: u32) -> Self {
        // Spec reading: the table is given for a frequency that is not one
        // with tables, as a range of them: it maps those with tables to
        // themselves too, so it is applied to every frequency. 7350 Hz is
        // not one with tables, and falls in the range of 8000 Hz.
        // The lowest frequency of each range, from the highest.
        const RANGES: [(u32, SamplingFrequency); 11] = [
            (92_017, SamplingFrequency::Hz96000),
            (75_132, SamplingFrequency::Hz88200),
            (55_426, SamplingFrequency::Hz64000),
            (46_009, SamplingFrequency::Hz48000),
            (37_566, SamplingFrequency::Hz44100),
            (27_713, SamplingFrequency::Hz32000),
            (23_004, SamplingFrequency::Hz24000),
            (18_783, SamplingFrequency::Hz22050),
            (13_856, SamplingFrequency::Hz16000),
            (11_502, SamplingFrequency::Hz12000),
            (9_391, SamplingFrequency::Hz11025),
        ];
        (RANGES.into_iter())
            .find(|&(lowest, _)| hz >= lowest)
            .map_or(Self::Hz8000, |(_, frequency)| frequency)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rates_map_to_their_tables_by_table_38() {
        use SamplingFrequency::*;
        let table = [
            (u32::MAX, Hz96000),
            (96_000, Hz96000),
            (92_017, Hz96000),
            (92_016, Hz88200),
            (88_200, Hz88200),
            (75_132, Hz88200),
            (75_131, Hz64000),
            (64_000, Hz64000),
            (55_426, Hz64000),
            (55_425, Hz48000),
            (48_000, Hz48000),
            (46_009, Hz48000),
            (46_008, Hz44100),
            (44_100, Hz44100),
            (37_566, Hz44100),
            (37_565, Hz32000),
            (32_000, Hz32000),
            (27_713, Hz32000),
            (27_712, Hz24000),
            (24_000, Hz24000),
            (23_004, Hz24000),
            (23_003, Hz22050),
            (22_050, Hz22050),
            (18_783, Hz22050),
            (18_782, Hz16000),
            (16_000, Hz16000),
            (13_856, Hz16000),
            (13_855, Hz12000),
            (12_000, Hz12000),
            (11_502, Hz12000),
            (11_501, Hz11025),
            (11_025, Hz11025),
            (9_391, Hz11025),
            (9_390, Hz8000),
            (8_000, Hz8000),
            (7_350, Hz8000),
            (1, Hz8000),
        ];
        for (hz, frequency) in table {
            assert_eq!(SamplingFrequency::for_rate(hz), frequency, "{hz}");
        }
        // Each frequency of an index has its own tables, but 7350 Hz.
        for (index, frequency) in [
            Hz96000, Hz88200, Hz64000, Hz48000, Hz44100, Hz32000, Hz24000, Hz22050, Hz16000,
            Hz12000, Hz11025, Hz8000,
        ]
        .into_iter()
        .enumerate()
        {
            assert_eq!(
                SamplingFrequency::for_rate(mpeg2(index as u32).unwrap()),
                frequency
            );
        }
    }

    #[test]
    fn indexes_follow_table_35_and_table_1_22() {
        let table = [
            96_000, 88_200, 64_000, 48_000, 44_100, 32_000, 24_000, 22_050, 16_000, 12_000, 11_025,
            8_000,
        ];
        for (index, hz) in table.into_iter().enumerate() {
            assert_eq!(mpeg2(index as u32), Some(hz));
            assert_eq!(mpeg4(index as u32), Some(hz));
        }
        assert_eq!(mpeg2(0xc), None);
        assert_eq!(mpeg4(0xc), Some(7_350));
        for index in 0xd..=0xf {
            assert_eq!(mpeg2(index), None);
            assert_eq!(mpeg4(index), None);
        }
    }
}
