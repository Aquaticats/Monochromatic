//! Paired number rows such as Track and Disc,
//! with their numbers and totals gathered separately.

/// Import the row bag that receives finished pair rows.
use crate::row_bag::RowBag;
/// Import the standard tag entry part marker.
use crate::standard_tag_entry::Part;
/// Import the text cleaner.
use crate::words::clean_text;

/// Numbers and totals for one paired row.
#[derive(Default)]
pub(crate) struct PairValues {
    /// Numbers found in any tag.
    numbers: Vec<String>,
    /// Totals found in any tag.
    totals: Vec<String>,
}

/// Every paired row a tag can fill.
#[derive(Default)]
pub(crate) struct Pairs {
    /// Track number and total.
    track: PairValues,
    /// Disc number and total.
    disc: PairValues,
    /// Movement number and total.
    movement: PairValues,
    /// Part number and total.
    part: PairValues,
    /// Volume number and total.
    volume: PairValues,
    /// TV season number and total.
    season: PairValues,
    /// TV episode number and total.
    episode: PairValues,
}

/// Collecting numbers and totals for paired rows.
impl Pairs {
    /// Puts a value into its pair side;
    /// returns false for parts that are not pairs.
    pub(crate) fn push(
        &mut self,
        part: Part,
        value: &str,
    ) -> bool {
        match part {
            Part::TrackNumber => push_unique(&mut self.track.numbers, value),
            Part::TrackTotal => push_unique(&mut self.track.totals, value),
            Part::DiscNumber => push_unique(&mut self.disc.numbers, value),
            Part::DiscTotal => push_unique(&mut self.disc.totals, value),
            Part::MovementNumber => push_unique(&mut self.movement.numbers, value),
            Part::MovementTotal => push_unique(&mut self.movement.totals, value),
            Part::PieceNumber => push_unique(&mut self.part.numbers, value),
            Part::PieceTotal => push_unique(&mut self.part.totals, value),
            Part::VolumeNumber => push_unique(&mut self.volume.numbers, value),
            Part::VolumeTotal => push_unique(&mut self.volume.totals, value),
            Part::SeasonNumber => push_unique(&mut self.season.numbers, value),
            Part::SeasonTotal => push_unique(&mut self.season.totals, value),
            Part::EpisodeNumber => push_unique(&mut self.episode.numbers, value),
            Part::EpisodeTotal => push_unique(&mut self.episode.totals, value),
            _ => return false,
        }
        return true;
    }

    /// Says whether a pair already has a number or total.
    pub(crate) fn filled(
        &self,
        part: &Part,
    ) -> bool {
        let picked = match part {
            Part::TrackNumber | Part::TrackTotal => Some(&self.track),
            Part::DiscNumber | Part::DiscTotal => Some(&self.disc),
            Part::MovementNumber | Part::MovementTotal => Some(&self.movement),
            Part::PieceNumber | Part::PieceTotal => Some(&self.part),
            Part::VolumeNumber | Part::VolumeTotal => Some(&self.volume),
            Part::SeasonNumber | Part::SeasonTotal => Some(&self.season),
            Part::EpisodeNumber | Part::EpisodeTotal => Some(&self.episode),
            _ => None,
        };
        let Some(values) = picked else {
            return false;
        };
        return !values.numbers.is_empty() || !values.totals.is_empty();
    }

    /// Builds the movement pair value when it has a side.
    pub(crate) fn movement_text(&self) -> Option<String> {
        return pair_text(&self.movement.numbers, &self.movement.totals);
    }

    /// Adds the recording and release paired rows.
    pub(crate) fn add_rows(
        &self,
        recording: &mut RowBag,
        release: &mut RowBag,
    ) {
        let recording_pairs = [("Track", &self.track), ("Disc", &self.disc)];
        for (label, pair) in recording_pairs {
            if let Some(value) = pair_text(&pair.numbers, &pair.totals) {
                recording.add_value(label, &value, false);
            }
        }
        let release_pairs = [
            ("Part", &self.part),
            ("Volume", &self.volume),
            ("TV season", &self.season),
            ("TV episode", &self.episode),
        ];
        for (label, pair) in release_pairs {
            if let Some(value) = pair_text(&pair.numbers, &pair.totals) {
                release.add_value(label, &value, false);
            }
        }
    }
}

/// Pushes a cleaned value once into a list.
fn push_unique(
    values: &mut Vec<String>,
    value: &str,
) {
    let cleaned = clean_text(value);
    if !cleaned.is_empty() && !values.contains(&cleaned) {
        values.push(cleaned);
    }
}

/// Joins numbers and totals into one row value.
pub(crate) fn pair_text(
    numbers: &[String],
    totals: &[String],
) -> Option<String> {
    if numbers.is_empty() && totals.is_empty() {
        return None;
    }
    let number_part = numbers.join(", ");
    let total_part = totals.join(", ");
    if number_part.is_empty() {
        return Some(total_part);
    }
    if total_part.is_empty() {
        return Some(number_part);
    }
    return Some(format!("{number_part} of {total_part}"));
}
