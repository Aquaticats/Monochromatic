// Copyright (c) 2026 StayBlue
// SPDX-License-Identifier: MIT

//! The channel configurations that a header or an `AudioSpecificConfig()`
//! gives by number.

/// An audio channel element that gives channels of the output.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A `single_channel_element()`.
    Single,
    /// A `channel_pair_element()`.
    Pair,
    /// An `lfe_channel_element()`.
    Lfe,
}

impl Kind {
    /// The channels of the element.
    pub fn channels(self) -> usize {
        match self {
            Self::Pair => 2,
            Self::Single | Self::Lfe => 1,
        }
    }
}

/// The speaker that a channel of the output is for,
/// as a channel
/// configuration names it (Table 42,
/// and Table 1.23 of ISO/IEC 14496-3).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Speaker {
    /// The center front speaker.
    FrontCenter,
    /// The left front speaker.
    FrontLeft,
    /// The right front speaker.
    FrontRight,
    /// The left front center speaker.
    FrontLeftCenter,
    /// The right front center speaker.
    FrontRightCenter,
    /// The left surround speaker.
    SurroundLeft,
    /// The right surround speaker.
    SurroundRight,
    /// The left side surround speaker.
    SideSurroundLeft,
    /// The right side surround speaker.
    SideSurroundRight,
    /// The left rear surround speaker.
    RearSurroundLeft,
    /// The right rear surround speaker.
    RearSurroundRight,
    /// The rear center speaker.
    RearCenter,
    /// The low frequency enhancement speaker.
    LowFrequency,
    /// The left front low frequency enhancement speaker.
    LowFrequencyLeft,
    /// The right front low frequency enhancement speaker.
    LowFrequencyRight,
    /// The center front vertical height speaker.
    TopFrontCenter,
    /// The left front vertical height speaker.
    TopFrontLeft,
    /// The right front vertical height speaker.
    TopFrontRight,
    /// The left vertical height side surround speaker.
    TopSideLeft,
    /// The right vertical height side surround speaker.
    TopSideRight,
    /// The top center surround speaker.
    TopCenter,
    /// The left surround vertical height rear speaker.
    TopRearLeft,
    /// The right surround vertical height rear speaker.
    TopRearRight,
    /// The center vertical height rear speaker.
    TopRearCenter,
    /// The center front vertical bottom speaker.
    BottomFrontCenter,
    /// The left front vertical bottom speaker.
    BottomFrontLeft,
    /// The right front vertical bottom speaker.
    BottomFrontRight,
}

/// The audio channel elements of channel configuration `value`,
/// in the
/// order received,
/// if it has a default mapping:
/// 1 to 7 (Table 42),
/// and the
/// 11 to 14 that ISO/IEC 14496-3 adds (Table 1.23).
/// 0 has none,
/// as a
/// `program_config_element()` gives its channels,
/// and the others are
/// reserved.
pub fn elements(value: u32) -> Option<&'static [Kind]> {
    use Kind::{Lfe, Pair, Single};
    let elements: &[Kind] = match value {
        1 => &[Single],
        2 => &[Pair],
        3 => &[Single, Pair],
        4 => &[Single, Pair, Single],
        5 => &[Single, Pair, Pair],
        6 => &[Single, Pair, Pair, Lfe],
        7 => &[Single, Pair, Pair, Pair, Lfe],
        11 => &[Single, Pair, Pair, Single, Lfe],
        12 => &[Single, Pair, Pair, Pair, Lfe],
        13 => &[
            Single, Pair, Pair, Pair, Pair, Single, Lfe, Lfe, Single, Pair, Pair, Single, Pair,
            Single, Single, Pair,
        ],
        14 => &[Single, Pair, Pair, Lfe, Pair],
        _ => return None,
    };
    Some(elements)
}

/// The speaker of each channel of channel configuration `value`,
/// in the
/// order of its elements' channels,
/// if it has a default mapping (see
/// [`elements`]).
//
// Spec reading: Table 42 and Table 1.23 of ISO/IEC 14496-3 name some of
// the same speakers differently, and Table 1.23's names are taken for both:
// - configuration 4: Table 42's "left, right center front speakers" are
//   Table 1.23's "left, right front speakers", the only pair in front as in
//   configurations 2, 3 and 5; and its "rear surround", one channel, is
//   Table 1.23's "rear center speakers";
// - configuration 7: Table 42's "left, right outside front speakers" are
//   Table 1.23's "left, right front speakers", beside the inner pair that
//   both name "center front";
// - configurations 5 to 7: Table 42's "left surround, right surround rear
//   speakers" are Table 1.23's "left surround, right surround speakers";
// - Table 1.23's "rear surround left, right" of configuration 12 and "rear
//   left, right surround" of configuration 13 are the same speakers.
pub fn speakers(value: u32) -> Option<&'static [Speaker]> {
    use Speaker::*;
    let speakers: &[Speaker] = match value {
        1 => &[FrontCenter],
        2 => &[FrontLeft, FrontRight],
        3 => &[FrontCenter, FrontLeft, FrontRight],
        4 => &[FrontCenter, FrontLeft, FrontRight, RearCenter],
        5 => &[
            FrontCenter,
            FrontLeft,
            FrontRight,
            SurroundLeft,
            SurroundRight,
        ],
        6 => &[
            FrontCenter,
            FrontLeft,
            FrontRight,
            SurroundLeft,
            SurroundRight,
            LowFrequency,
        ],
        7 => &[
            FrontCenter,
            FrontLeftCenter,
            FrontRightCenter,
            FrontLeft,
            FrontRight,
            SurroundLeft,
            SurroundRight,
            LowFrequency,
        ],
        11 => &[
            FrontCenter,
            FrontLeft,
            FrontRight,
            SurroundLeft,
            SurroundRight,
            RearCenter,
            LowFrequency,
        ],
        12 => &[
            FrontCenter,
            FrontLeft,
            FrontRight,
            SurroundLeft,
            SurroundRight,
            RearSurroundLeft,
            RearSurroundRight,
            LowFrequency,
        ],
        13 => &[
            FrontCenter,
            FrontLeftCenter,
            FrontRightCenter,
            FrontLeft,
            FrontRight,
            SideSurroundLeft,
            SideSurroundRight,
            RearSurroundLeft,
            RearSurroundRight,
            RearCenter,
            LowFrequencyLeft,
            LowFrequencyRight,
            TopFrontCenter,
            TopFrontLeft,
            TopFrontRight,
            TopSideLeft,
            TopSideRight,
            TopCenter,
            TopRearLeft,
            TopRearRight,
            TopRearCenter,
            BottomFrontCenter,
            BottomFrontLeft,
            BottomFrontRight,
        ],
        14 => &[
            FrontCenter,
            FrontLeft,
            FrontRight,
            SurroundLeft,
            SurroundRight,
            LowFrequency,
            TopFrontLeft,
            TopFrontRight,
        ],
        _ => return None,
    };
    Some(speakers)
}

/// The channels of channel configuration `value`,
/// the low frequency
/// enhancement channels among them,
/// if it has a default mapping (see
/// [`elements`]).
pub fn channels(value: u32) -> Option<usize> {
    elements(value).map(|elements| elements.iter().map(|e| e.channels()).sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_follow_table_42_and_table_1_23() {
        let table = [
            (0, None),
            (1, Some(1)),
            (2, Some(2)),
            (3, Some(3)),
            (4, Some(4)),
            (5, Some(5)),
            (6, Some(6)),
            (7, Some(8)),
            (8, None),
            (9, None),
            (10, None),
            (11, Some(7)),
            (12, Some(8)),
            (13, Some(24)),
            (14, Some(8)),
            (15, None),
        ];
        for (value, count) in table {
            assert_eq!(channels(value), count, "{value}");
            assert_eq!(speakers(value).map(<[_]>::len), count, "{value}");
        }
    }

    #[test]
    fn no_configuration_names_a_speaker_twice() {
        for value in 0..16 {
            let speakers = speakers(value).unwrap_or_default();
            for (i, speaker) in speakers.iter().enumerate() {
                assert!(!speakers[..i].contains(speaker), "{value}: {speaker:?}");
            }
        }
    }
}
