// Copyright (c) 2026 StayBlue
// SPDX-License-Identifier: MIT

//! Where the channels of a `raw_data_block()`'s audio channel elements go
//! in the output (clause 8.5.3).

use crate::Error;
use crate::ProgramConfig;
use crate::channel_configuration::{self, Kind, Speaker};
use crate::program_config::Height;
use crate::raw_data_block::{Element, RawDataBlock};

/// The audio channel elements of each `raw_data_block()` of a stream,
/// in
/// the order their channels take in the output,
/// and the speakers of their
/// channels where the configuration places them.
//
// Spec gap: the standards map elements to speakers (clause 8.5.3, and
// ISO/IEC 14496-3, Table 1.23), and do not order the channels of a
// decoder's output. They are given in the order in which the configuration
// lists their elements, as its speakers are: those of a channel
// configuration in the order received, those of a program_config_element()
// front, side and back, then low frequency enhancement, each list in its
// order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Layout {
    /// The elements of a channel configuration that has a default mapping,
    /// in the order received (clause 8.5.3.1).
    Configuration(u8),
    /// Elements of these kinds,
    /// in the order received:
    /// those of the
    /// implicit channel mapping (clause 8.5.3.3).
    Order {
        kinds: Vec<Kind>,
        speakers: Option<Vec<Speaker>>,
    },
    /// The elements of a `program_config_element()` by their kind and
    /// `element_instance_tag` (clause 8.5.3.2):
    /// front,
    /// side and back,
    /// then
    /// low frequency enhancement.
    Program {
        elements: Vec<(Kind, u8)>,
        speakers: Option<Vec<Speaker>>,
    },
}

/// The audio channel elements of a [`Layout`].
enum Elements<'a> {
    /// Of these kinds,
    /// in the order received.
    Kinds(&'a [Kind]),
    /// Of these kinds and `element_instance_tag`s.
    Tagged(&'a [(Kind, u8)]),
}

/// The kind of `element`,
/// if it gives channels of the output.
fn kind(element: &Element) -> Option<Kind> {
    match element {
        Element::Single { .. } => Some(Kind::Single),
        Element::Pair(_) => Some(Kind::Pair),
        Element::Lfe { .. } => Some(Kind::Lfe),
        Element::Coupling(_) => None,
    }
}

impl Layout {
    /// The layout of channel configuration `value`,
    /// if it has a default
    /// mapping.
    pub fn configuration(value: u32) -> Option<Self> {
        // Spec reading: Table 42 lists the elements "in order received", and
        // does not give their element_instance_tags; any tag is taken.
        channel_configuration::elements(value)?;
        Some(Self::Configuration(u8::try_from(value).ok()?))
    }

    /// The elements,
    /// by their kinds in the order received where the layout
    /// gives no tags.
    fn elements(&self) -> Elements<'_> {
        match self {
            Self::Configuration(value) => Elements::Kinds(
                channel_configuration::elements(u32::from(*value)).unwrap_or_default(),
            ),
            Self::Order { kinds, .. } => Elements::Kinds(kinds),
            Self::Program { elements, .. } => Elements::Tagged(elements),
        }
    }

    /// The layout of no elements,
    /// which gives no channels.
    pub fn empty() -> Self {
        Self::Order {
            kinds: Vec::new(),
            speakers: None,
        }
    }

    /// The speaker of each channel,
    /// where the configuration places them.
    pub fn speakers(&self) -> Option<&[Speaker]> {
        match self {
            Self::Configuration(value) => channel_configuration::speakers(u32::from(*value)),
            Self::Order { speakers, .. } | Self::Program { speakers, .. } => speakers.as_deref(),
        }
    }

    /// The layout that `program_config` gives.
    pub fn program(program_config: &ProgramConfig) -> Self {
        let pair = |e: &crate::ChannelElement| match e.pair {
            true => (Kind::Pair, e.tag),
            false => (Kind::Single, e.tag),
        };
        let speakers = (program_config.front().iter())
            .chain(program_config.side())
            .chain(program_config.back())
            .map(pair);
        let lfe = program_config.lfe().iter().map(|&tag| (Kind::Lfe, tag));
        Self::Program {
            elements: speakers.chain(lfe).collect(),
            speakers: program_speakers(program_config),
        }
    }

    /// The implicit layout of `block`,
    /// the first of its stream:
    /// its
    /// elements in the order received (clause 8.5.3.3).
    pub fn implicit(block: &RawDataBlock<'_>) -> Self {
        // Spec reading: the implicit mapping assigns speakers to the SCEs,
        // then the CPEs or pairs of SCEs, then the SCEs after them, and the
        // LFEs, by their number (clause 8.5.3.3). The channels are kept in
        // the order their elements are received, which is that of their
        // speakers where the SCEs, CPEs and LFEs come in that order.
        let kinds: Vec<Kind> = block.elements.iter().filter_map(kind).collect();
        let speakers = implicit_speakers(&kinds);
        Self::Order { kinds, speakers }
    }

    /// Whether it is of a single channel element alone.
    pub fn is_single(&self) -> bool {
        match self.elements() {
            Elements::Kinds(kinds) => kinds == [Kind::Single],
            Elements::Tagged(elements) => matches!(elements, [(Kind::Single, _)]),
        }
    }

    /// The channels of the output.
    pub fn channels(&self) -> usize {
        match self.elements() {
            Elements::Kinds(kinds) => kinds.iter().map(|k| k.channels()).sum(),
            Elements::Tagged(elements) => elements.iter().map(|(k, _)| k.channels()).sum(),
        }
    }

    /// The first channel in the output of each of `block`'s elements,
    /// in
    /// the block's order:
    /// `None` for those that give no channel of the
    /// output.
    ///
    /// Fails where the block's elements are not those of the layout.
    pub fn place(&self, block: &RawDataBlock<'_>) -> Result<Vec<Option<usize>>, Error> {
        let elements = block.elements.iter();
        let mismatch =
            || Error::invalid("a raw_data_block() whose elements differ from the configuration's");
        let mut placed = 0;
        let channels: Vec<Option<usize>> = match self.elements() {
            // Spec reading: "The number of front, side and back channels as
            // specified in the PCE must be present in that block and all
            // subsequent raw_data_block()'s" (clause 8.5.3.2), and the
            // elements of the implicit mapping "may not change within the
            // bitstream without sending a program_config_element()" (clause
            // 8.5.3.3). This is taken for every configuration, a channel
            // configuration's too, and for the low frequency enhancement
            // channels: each block holds the layout's elements, in the
            // layout's order where it gives no tags, and no others.
            Elements::Kinds(kinds) => {
                let mut first = 0;
                elements
                    .map(|element| {
                        let Some(kind) = kind(element) else {
                            return Ok(None);
                        };
                        if kinds.get(placed) != Some(&kind) {
                            return Err(mismatch());
                        }
                        placed += 1;
                        first += kind.channels();
                        Ok(Some(first - kind.channels()))
                    })
                    .collect::<Result<_, _>>()?
            }
            Elements::Tagged(listed) => elements
                .map(|element| {
                    let Some(kind) = kind(element) else {
                        return Ok(None);
                    };
                    let at = (listed.iter())
                        .position(|&listed| listed == (kind, element.tag()))
                        .ok_or_else(mismatch)?;
                    placed += 1;
                    let before = listed[..at].iter().map(|(k, _)| k.channels()).sum();
                    Ok(Some(before))
                })
                .collect::<Result<_, _>>()?,
        };
        // The block's tags are unique within each kind of element, so that
        // no listed element is placed twice.
        let listed = match self.elements() {
            Elements::Kinds(kinds) => kinds.len(),
            Elements::Tagged(elements) => elements.len(),
        };
        if placed != listed {
            return Err(mismatch());
        }
        Ok(channels)
    }
}

/// Where a group's elements of one height go (clause 8.5.3.2):
/// a center
/// channel before the pairs,
/// pairs of a left and a right channel in the
/// order listed,
/// and a center channel after them.
struct Places {
    first: bool,
    /// Of each pair,
    /// whether it is of two single channel elements.
    pairs: Vec<bool>,
    last: bool,
}

/// Where a group's lone single channel element,
/// if any,
/// goes.
#[derive(Clone, Copy)]
enum Center {
    /// Before the pairs,
    /// as of the front channels.
    First,
    /// After the pairs,
    /// as of the back channels.
    Last,
    /// Nowhere:
    /// the side channels are only pairs.
    None,
}

/// The places of `elements`,
/// of a group and a height,
/// each by whether it is
/// a `channel_pair_element()`,
/// if the standard places them.
//
// Spec reading: "In this list, a center channel SCE, if any, must come
// first, and any other SCE's must appear in pairs, constituting an LR pair"
// of the front channels, the side channels are "CPE's, or [...] pairs of
// SCE's", and of the back channels "any SCE's except the last SCE must be
// paired" (clause 8.5.3.2). A list of an odd number of SCEs has its center
// channel, first in the front and last in the back, and one of an even
// number has none, as "if only two SCE's are specified, this signifies one
// LR stereophonic pair"; the others form pairs with the SCE next to them.
// Lists that break these rules have no places.
fn places(elements: &[bool], center: Center) -> Option<Places> {
    let mut rest = elements;
    let (mut first, mut last) = (false, false);
    if elements.iter().filter(|&&pair| !pair).count() % 2 == 1 {
        let (&pair, others) = match center {
            Center::First => rest.split_first()?,
            Center::Last => rest.split_last()?,
            Center::None => return None,
        };
        if pair {
            return None;
        }
        rest = others;
        first = matches!(center, Center::First);
        last = matches!(center, Center::Last);
    }
    let mut pairs = Vec::new();
    while let Some((&pair, others)) = rest.split_first() {
        rest = match (pair, others.split_first()) {
            (true, _) => others,
            (false, Some((false, others))) => others,
            (false, _) => return None,
        };
        pairs.push(!pair);
    }
    Some(Places { first, pairs, last })
}

/// The speakers of a group's elements of one height,
/// at `places`:
/// the
/// `center` speaker of a lone single channel element,
/// and the first of
/// `pairs` for the pairs in order,
/// if there are enough.
fn place(places: &Places, center: Option<Speaker>, pairs: &[[Speaker; 2]]) -> Option<Vec<Speaker>> {
    let pairs = pairs.get(..places.pairs.len())?;
    let first = if places.first { Some(center?) } else { None };
    let last = if places.last { Some(center?) } else { None };
    Some(
        first
            .into_iter()
            .chain(pairs.iter().flatten().copied())
            .chain(last)
            .collect(),
    )
}

/// The speakers of the channels of `program_config`,
/// where the standard
/// places them,
/// in the order of its elements.
//
// Spec reading: clause 8.5.3.2 places each element within its group, from
// the center outwards, and does not name the speakers. They are named as
// the channel configurations that have the same elements name theirs
// (Table 42, and ISO/IEC 14496-3, Table 1.23):
// - front: a center channel, then a pair, the left and right front
//   speakers; or a pair of front center speakers and that of the front
//   speakers, from the center outwards, as in configuration 7;
// - side: a pair, the side surround speakers of configuration 13;
// - back, from the outside in: a pair, the surround speakers of
//   configurations 5 and 6, and a second, the rear surround speakers of
//   configuration 12, and a lone SCE, the rear center speaker of
//   configurations 4 and 11. Beside side channels, the pair is that of the
//   rear surround speakers, as in configuration 13. Two SCEs, alone or
//   after a CPE, are "Left and Right Rear center" (clause 8.5.3.2), which
//   is taken to set them apart from the surround speakers that a CPE alone
//   gives: the rear surround speakers. Three SCEs are not two, and give the
//   surround speakers and the rear center speaker, as a CPE and an SCE do;
// - one low frequency enhancement channel.
// Of top and bottom speakers (ISO/IEC 14496-3, Table 4.90), the elements of
// a group at each height are placed as those of normal height, and named as
// configurations 13 and 14 name them: front, a center and a pair, top and
// bottom; side, a pair, top; back, a pair and a center, top.
// Settled by decoding with ffmpeg (black box), in
// `ffmpeg_places_the_channels_of_programs_as_this_decoder_does` in
// `conformance/tests/encoders.rs`, for the front center pair inside the
// front pair, the side pair, the back pair alone, with a center after it,
// and the two back pairs from the outside in: ffmpeg places each channel
// at the speaker named here. It does not read the height extension.
//
// Spec gap: groups of more elements, such as three pairs in front or two at
// the sides, a lone SCE at the sides, at any height, where configuration 13
// has its top center speaker, multiple LFEs, of which "no speaker mapping
// is defined" in the implicit mapping (clause 8.5.3.3), side and back
// channels at the bottom, and reserved heights, are not named: the
// program's channels have no speakers.
fn program_speakers(program_config: &ProgramConfig) -> Option<Vec<Speaker>> {
    use Speaker::*;
    let heights = program_config.heights();
    let (front_heights, others) = heights.split_at(program_config.front().len());
    let (side_heights, back_heights) = others.split_at(program_config.side().len());
    // Each group's elements of one height, by whether each is a pair: of
    // normal height, then top, then bottom, the order in which they "shall
    // follow" (ISO/IEC 14496-3, clause 4.5.1.3.1.1).
    let tiers = |elements: &[crate::ChannelElement], heights: &[Option<Height>]| {
        let heights: Vec<Height> = heights.iter().copied().collect::<Option<_>>()?;
        if !heights.is_sorted() {
            return None;
        }
        let tier = |height| -> Vec<bool> {
            (elements.iter().zip(&heights))
                .filter(|&(_, &h)| h == height)
                .map(|(e, _)| e.pair)
                .collect()
        };
        Some([Height::Normal, Height::Top, Height::Bottom].map(tier))
    };
    let [front, front_top, front_bottom] = tiers(program_config.front(), front_heights)?;
    let [side, side_top, side_bottom] = tiers(program_config.side(), side_heights)?;
    let [back, back_top, back_bottom] = tiers(program_config.back(), back_heights)?;
    if !side_bottom.is_empty() || !back_bottom.is_empty() {
        return None;
    }

    let mut speakers = Vec::with_capacity(program_config.channels());
    let front_places = places(&front, Center::First)?;
    let front_pairs: &[[Speaker; 2]] = match front_places.pairs.len() {
        1 => &[[FrontLeft, FrontRight]],
        _ => &[[FrontLeftCenter, FrontRightCenter], [FrontLeft, FrontRight]],
    };
    speakers.extend(place(&front_places, Some(FrontCenter), front_pairs)?);
    let top = places(&front_top, Center::First)?;
    speakers.extend(place(
        &top,
        Some(TopFrontCenter),
        &[[TopFrontLeft, TopFrontRight]],
    )?);
    let bottom = places(&front_bottom, Center::First)?;
    speakers.extend(place(
        &bottom,
        Some(BottomFrontCenter),
        &[[BottomFrontLeft, BottomFrontRight]],
    )?);

    let side_places = places(&side, Center::None)?;
    speakers.extend(place(
        &side_places,
        None,
        &[[SideSurroundLeft, SideSurroundRight]],
    )?);
    let top = places(&side_top, Center::None)?;
    speakers.extend(place(&top, None, &[[TopSideLeft, TopSideRight]])?);

    let back_places = places(&back, Center::Last)?;
    let surround = [SurroundLeft, SurroundRight];
    let rear_surround = [RearSurroundLeft, RearSurroundRight];
    let rear_center_pair = back_places.pairs == [true] && !back_places.last;
    let back_pairs: &[[Speaker; 2]] = match back_places.pairs.len() {
        _ if !side_places.pairs.is_empty() || rear_center_pair => &[rear_surround],
        1 => &[surround],
        _ => &[surround, rear_surround],
    };
    speakers.extend(place(&back_places, Some(RearCenter), back_pairs)?);
    let top = places(&back_top, Center::Last)?;
    speakers.extend(place(
        &top,
        Some(TopRearCenter),
        &[[TopRearLeft, TopRearRight]],
    )?);

    match program_config.lfe() {
        [] => {}
        [_] => speakers.push(LowFrequency),
        _ => return None,
    }
    Some(speakers)
}

/// The speakers of the channels of elements of `kinds`,
/// in the order
/// received,
/// where the implicit channel mapping names them (clause
/// 8.5.3.3).
//
// Spec reading: the implicit mapping places SCEs "from center front
// outwards and back to center rear", then CPEs and pairs of SCEs "pairwise
// until reaching either center back pair", then SCEs to the center back,
// and does not say where the front channels end. One pair, after the front
// center channel or alone, is taken as the left and right front speakers,
// and an odd SCE after the CPEs as the rear center speaker, as in channel
// configuration 4.
//
// Spec gap: of more than one pair, and of several LFEs, where "no speaker
// mapping is defined", the speakers are not named.
fn implicit_speakers(kinds: &[Kind]) -> Option<Vec<Speaker>> {
    use Speaker::*;
    let run = |from: &[Kind], kind| from.iter().take_while(|&&k| k == kind).count();
    let front = run(kinds, Kind::Single);
    let pairs = run(&kinds[front..], Kind::Pair);
    let back = run(&kinds[front + pairs..], Kind::Single);
    let lfe = run(&kinds[front + pairs + back..], Kind::Lfe);
    if front + pairs + back + lfe != kinds.len() || front / 2 + pairs + back / 2 > 1 || lfe > 1 {
        return None;
    }
    let mut speakers = Vec::with_capacity(kinds.len() + 1);
    if front % 2 == 1 {
        speakers.push(FrontCenter);
    }
    for _ in 0..front / 2 + pairs + back / 2 {
        speakers.extend([FrontLeft, FrontRight]);
    }
    if back % 2 == 1 {
        speakers.push(RearCenter);
    }
    if lfe == 1 {
        speakers.push(LowFrequency);
    }
    Some(speakers)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::program_config::tests::{bytes, height_extension, program};
    use crate::raw_data_block::Config;
    use crate::sampling_frequency::SamplingFrequency;

    /// A silent long `individual_channel_stream()` of no bands.
    const SILENT: &str = "01100100 0 00 0 000000 0 0 0 0";

    /// A block of `elements`,
    /// each by its kind and tag,
    /// and `ID_END`.
    fn block(elements: &[(Kind, u8)]) -> RawDataBlock<'static> {
        let mut digits = String::new();
        for &(kind, tag) in elements {
            let id = match kind {
                Kind::Single => "000",
                Kind::Pair => "001",
                Kind::Lfe => "011",
            };
            digits += &format!("{id} {tag:04b} ");
            match kind {
                // common_window 0, and two streams.
                Kind::Pair => digits += &format!("0 {SILENT} {SILENT} "),
                _ => digits += &format!("{SILENT} "),
            }
        }
        digits += "111";
        let config = Config {
            frequency: SamplingFrequency::Hz48000,
        };
        RawDataBlock::read(bytes(&digits).leak(), config, None).unwrap()
    }

    #[test]
    fn a_configuration_places_its_elements_in_order() {
        let layout = Layout::configuration(6).unwrap();
        assert_eq!(layout.channels(), 6);
        use Kind::*;
        let five_one = block(&[(Single, 0), (Pair, 0), (Pair, 1), (Lfe, 0)]);
        assert_eq!(
            layout.place(&five_one).unwrap(),
            [Some(0), Some(1), Some(3), Some(5)]
        );
        // Any tags; but not another order, nor fewer or more elements.
        let tags = block(&[(Single, 3), (Pair, 7), (Pair, 2), (Lfe, 9)]);
        assert!(layout.place(&tags).is_ok());
        for elements in [
            &[(Single, 0), (Pair, 0), (Lfe, 0), (Pair, 1)][..],
            &[(Single, 0), (Pair, 0), (Pair, 1)],
            &[(Single, 0), (Pair, 0), (Pair, 1), (Lfe, 0), (Single, 1)],
        ] {
            assert!(layout.place(&block(elements)).is_err(), "{elements:?}");
        }
    }

    #[test]
    fn a_program_places_its_elements_by_tag() {
        use Kind::*;
        let layout = Layout::Program {
            elements: vec![(Single, 0), (Single, 15), (Lfe, 2)],
            speakers: None,
        };
        assert_eq!(layout.channels(), 3);
        let shuffled = block(&[(Lfe, 2), (Single, 15), (Single, 0)]);
        assert_eq!(
            layout.place(&shuffled).unwrap(),
            [Some(2), Some(1), Some(0)]
        );
        for elements in [
            &[(Single, 0), (Single, 15)][..],
            &[(Single, 0), (Single, 14), (Lfe, 2)],
            &[(Single, 0), (Single, 15), (Lfe, 2), (Single, 1)],
            &[(Single, 0), (Lfe, 15), (Lfe, 2)],
        ] {
            assert!(layout.place(&block(elements)).is_err(), "{elements:?}");
        }
    }

    #[test]
    fn the_implicit_layout_is_that_of_the_first_block() {
        use Kind::*;
        let first = block(&[(Pair, 4), (Single, 1)]);
        let layout = Layout::implicit(&first);
        let speakers = Some(vec![
            Speaker::FrontLeft,
            Speaker::FrontRight,
            Speaker::RearCenter,
        ]);
        let kinds = vec![Pair, Single];
        assert_eq!(layout, Layout::Order { kinds, speakers });
        assert_eq!(layout.place(&first).unwrap(), [Some(0), Some(2)]);
        assert!(layout.place(&block(&[(Single, 1), (Pair, 4)])).is_err());
    }

    /// The speakers of a program of these groups (see [`Groups`]),
    /// and
    /// `comment`.
    fn speakers(
        (front, side, back, lfe): (&[bool], &[bool], &[bool], usize),
        comment: &[u8],
    ) -> Option<Vec<Speaker>> {
        let program_config = program(front, side, back, lfe, comment);
        let layout = Layout::program(&program_config);
        if let Some(speakers) = layout.speakers() {
            assert_eq!(speakers.len(), layout.channels());
        }
        layout.speakers().map(<[_]>::to_vec)
    }

    const SCE: bool = false;
    const CPE: bool = true;

    /// The front,
    /// side and back elements of a program,
    /// each by whether it
    /// is a pair,
    /// and its LFEs.
    type Groups = (&'static [bool], &'static [bool], &'static [bool], usize);

    /// A program's [`Groups`] and the speakers that it names.
    type Named = (Groups, &'static [Speaker]);

    #[test]
    fn a_program_names_the_speakers_of_its_groups() {
        use Speaker::*;
        let cases: &[Named] = &[
            // Stereo, and mono.
            ((&[CPE], &[], &[], 0), &[FrontLeft, FrontRight]),
            ((&[SCE], &[], &[], 0), &[FrontCenter]),
            // "If only two SCE's are specified, this signifies one LR
            // stereophonic pair."
            ((&[SCE, SCE], &[], &[], 0), &[FrontLeft, FrontRight]),
            // A single channel and an LFE.
            ((&[SCE], &[], &[], 1), &[FrontCenter, LowFrequency]),
            // 5.1, as configuration 6 names it.
            (
                (&[SCE, CPE], &[], &[CPE], 1),
                &[
                    FrontCenter,
                    FrontLeft,
                    FrontRight,
                    SurroundLeft,
                    SurroundRight,
                    LowFrequency,
                ],
            ),
            // 5.1 of side channels.
            (
                (&[SCE, CPE], &[CPE], &[], 1),
                &[
                    FrontCenter,
                    FrontLeft,
                    FrontRight,
                    SideSurroundLeft,
                    SideSurroundRight,
                    LowFrequency,
                ],
            ),
            // A back pair alone, and the center after it.
            ((&[], &[], &[CPE], 0), &[SurroundLeft, SurroundRight]),
            ((&[], &[], &[SCE], 0), &[RearCenter]),
            (
                (&[SCE, CPE], &[], &[CPE, SCE], 1),
                &[
                    FrontCenter,
                    FrontLeft,
                    FrontRight,
                    SurroundLeft,
                    SurroundRight,
                    RearCenter,
                    LowFrequency,
                ],
            ),
            // Two pairs in front, from the center outwards, as in
            // configuration 7.
            (
                (&[SCE, CPE, CPE], &[], &[CPE], 1),
                &[
                    FrontCenter,
                    FrontLeftCenter,
                    FrontRightCenter,
                    FrontLeft,
                    FrontRight,
                    SurroundLeft,
                    SurroundRight,
                    LowFrequency,
                ],
            ),
            // Two pairs at the back, from the outside in, as in
            // configuration 12, and a center after them.
            (
                (&[SCE, CPE], &[], &[CPE, CPE, SCE], 0),
                &[
                    FrontCenter,
                    FrontLeft,
                    FrontRight,
                    SurroundLeft,
                    SurroundRight,
                    RearSurroundLeft,
                    RearSurroundRight,
                    RearCenter,
                ],
            ),
            // Two SCEs at the back, alone or after a CPE, are "Left and
            // Right Rear center".
            (
                (&[CPE], &[], &[SCE, SCE], 0),
                &[FrontLeft, FrontRight, RearSurroundLeft, RearSurroundRight],
            ),
            (
                (&[CPE], &[], &[CPE, SCE, SCE], 0),
                &[
                    FrontLeft,
                    FrontRight,
                    SurroundLeft,
                    SurroundRight,
                    RearSurroundLeft,
                    RearSurroundRight,
                ],
            ),
            // Beside side channels, the back pair is that of the rear
            // surround speakers, as in configuration 13.
            (
                (&[SCE, CPE], &[SCE, SCE], &[CPE, SCE], 1),
                &[
                    FrontCenter,
                    FrontLeft,
                    FrontRight,
                    SideSurroundLeft,
                    SideSurroundRight,
                    RearSurroundLeft,
                    RearSurroundRight,
                    RearCenter,
                    LowFrequency,
                ],
            ),
        ];
        for &(groups, expected) in cases {
            assert_eq!(
                speakers(groups, b"").as_deref(),
                Some(expected),
                "{groups:?}"
            );
        }
    }

    #[test]
    fn a_program_that_the_standard_does_not_place_has_no_speakers() {
        let cases: &[Groups] = &[
            // Three pairs in front, two at the sides, three at the back.
            (&[SCE, CPE, CPE, CPE], &[], &[], 0),
            (&[CPE], &[CPE, CPE], &[], 0),
            (&[CPE], &[], &[CPE, CPE, CPE], 0),
            // Three surround pairs, of the sides and the back.
            (&[CPE], &[CPE], &[CPE, CPE], 0),
            // A center channel that is not first in front, or last at the
            // back, or one at the sides.
            (&[CPE, SCE], &[], &[], 0),
            (&[SCE, CPE, SCE], &[], &[], 0),
            (&[CPE], &[], &[SCE, CPE], 0),
            (&[CPE], &[SCE], &[], 0),
            // SCEs that are not next to each other.
            (&[SCE, CPE, SCE, SCE, CPE, SCE], &[], &[], 0),
            // Two LFEs.
            (&[CPE], &[], &[], 2),
        ];
        for &groups in cases {
            assert_eq!(speakers(groups, b""), None, "{groups:?}");
        }
    }

    #[test]
    fn a_height_extension_names_top_and_bottom_speakers() {
        use Speaker::*;
        // 5.1 with a top front pair, as configuration 14, and a top back
        // pair, and the bottom front.
        let front = [SCE, CPE, CPE, SCE, CPE];
        let back = [CPE, CPE];
        let comment = height_extension(&[0, 0, 1, 2, 2, 0, 1]);
        assert_eq!(
            speakers((&front, &[], &back, 1), &comment).unwrap(),
            [
                FrontCenter,
                FrontLeft,
                FrontRight,
                TopFrontLeft,
                TopFrontRight,
                BottomFrontCenter,
                BottomFrontLeft,
                BottomFrontRight,
                SurroundLeft,
                SurroundRight,
                TopRearLeft,
                TopRearRight,
                LowFrequency,
            ]
        );
        // Without its height extension, the top pair would be taken for
        // the front center pair.
        assert_eq!(
            speakers((&front[..3], &[], &[], 0), b"").unwrap()[1],
            FrontLeftCenter
        );
        for heights in [
            // Top before normal height.
            &[1, 0, 0][..],
            // Bottom at the side.
            &[0, 0, 2],
            // Reserved.
            &[0, 3, 0],
        ] {
            let comment = height_extension(heights);
            assert_eq!(
                speakers((&[SCE, CPE], &[CPE], &[], 0), &comment),
                None,
                "{heights:?}"
            );
        }
    }

    #[test]
    fn the_implicit_mapping_names_the_speakers_of_one_pair() {
        use Kind::*;
        use Speaker::*;
        let cases: &[(&[Kind], Option<&[Speaker]>)] = &[
            (&[Single], Some(&[FrontCenter])),
            (&[Single, Single], Some(&[FrontLeft, FrontRight])),
            (&[Pair, Lfe], Some(&[FrontLeft, FrontRight, LowFrequency])),
            (
                &[Single, Single, Single],
                Some(&[FrontCenter, FrontLeft, FrontRight]),
            ),
            (
                &[Single, Pair, Single],
                Some(&[FrontCenter, FrontLeft, FrontRight, RearCenter]),
            ),
            // Of two pairs, the standard does not say which are in front.
            (&[Single, Pair, Pair, Lfe], None),
            (&[Single, Single, Pair], None),
            // An order that the mapping does not have.
            (&[Pair, Single, Pair], None),
            (&[Lfe, Pair], None),
            // Several LFEs.
            (&[Pair, Lfe, Lfe], None),
        ];
        for &(kinds, expected) in cases {
            assert_eq!(implicit_speakers(kinds).as_deref(), expected, "{kinds:?}");
        }
    }

    /// No program names a speaker twice,
    /// nor any other than of each
    /// channel.
    #[test]
    fn no_program_names_a_speaker_twice() {
        // Every group of up to four elements, and up to two LFEs.
        let groups: Vec<Vec<bool>> = (0..=4)
            .flat_map(|len| {
                (0..1 << len).map(move |bits| (0..len).map(|i| (bits >> i) & 1 == 1).collect())
            })
            .collect();
        let mut named = 0;
        for front in &groups {
            for side in groups.iter().filter(|g| g.len() <= 2) {
                for back in &groups {
                    for lfe in 0..=2 {
                        let Some(speakers) = speakers((front, side, back, lfe), b"") else {
                            continue;
                        };
                        named += 1;
                        for (i, speaker) in speakers.iter().enumerate() {
                            assert!(
                                !speakers[..i].contains(speaker),
                                "{front:?} {side:?} {back:?}"
                            );
                        }
                    }
                }
            }
        }
        assert!(named > 100, "{named}");
    }
}
