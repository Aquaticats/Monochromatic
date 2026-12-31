//! What:
//!     Sorts a file's tag records into the row bags of their D188 sections.
//!     It also gathers paired track and disc numbers and movement numbers,
//!     and gives ID3v1 records their low priority.
//! Why:
//!     Tags reach this package from many formats and standards,
//!     and D188 fixes where each label appears and in what order.
//!     One gathering step means every format's tags land in the same groups without each reader
//!     repeating the section and ordering rules.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function gatherTags(records: TagRecord[]): Gathered { /* ... */ }
//! ```

/// What:
///     Import the paired number collector.
///     `Pairs` stores track,
///     disc,
///     movement,
///     part,
///     volume,
///     season and episode numbers and totals separately until they become rows.
/// Why:
///     A number and its total can arrive in different tags,
///     so they must be collected apart and joined after every record is placed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Pairs } from './pair_rows.rs';
/// ```
use crate::pair_rows::Pairs;
/// What:
///     Import the public row type.
///     `FactRow` is one finished label-and-value line that both apps display.
/// Why:
///     The movement row and the ordered Release rows are built as these finished rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FactRow } from './public_types.rs';
/// ```
use crate::public_types::FactRow;
/// What:
///     Import the row bag that collects values by label.
///     `RowBag` keeps one row per label,
///     removes duplicate values and remembers display order.
/// Why:
///     Each D188 section is gathered into its own bag before the rows are finalized.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RowBag } from './row_bag.rs';
/// ```
use crate::row_bag::RowBag;
/// What:
///     Import the standard tag entry types and resolver.
///     `Part` says whether a tag is a plain value,
///     a date or one side of a paired number.
///     `Section` names the D188 group the row belongs to.
///     `StandardEntry` is the resolved label,
///     section,
///     value and display flag for one standard tag kind.
///     `standard_tag_entry` looks that entry up from a record's standard tag.
/// Why:
///     Every non-ID3v1 tag goes through the one standard tag table,
///     and the returned entry decides where and how the value is placed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Part, Section, standardTagEntry, type StandardEntry } from './standard_tag_entry.rs';
/// ```
use crate::standard_tag_entry::{
    Part,
    Section,
    StandardEntry,
    standard_tag_entry,
};
/// What:
///     Import the tag record type.
///     `TagRecord` is one raw tag key and display text with its optional standard meaning
///     and whether it came from an ID3v1 tag.
/// Why:
///     This file reads the standard meaning,
///     raw text and ID3v1 priority from each record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TagRecord } from './tags.rs';
/// ```
use crate::tags::TagRecord;
/// What:
///     Import the text cleaner.
///     `clean_text` removes control characters and normalizes line endings from display text.
/// Why:
///     Movement names are cleaned before they are checked for duplicates and joined into the Movement row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { cleanText } from './words.rs';
/// ```
use crate::words::clean_text;

/// What:
///     `RECORDING_ORDER: &[&str]` is the D188 display order of the recording's own rows,
///     from Title through Genre.
///     `&[&str]` is a borrowed slice of borrowed string literals;
///     its sibling `Vec<String>` would own heap strings for words that never change.
/// Why:
///     The dialog shows these rows in a fixed order without a heading,
///     so the ordering step sorts the recording bag by this list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RECORDING_ORDER = ['Title', 'Subtitle', ... , 'Genre'] as const;
/// ```
pub(crate) const RECORDING_ORDER: &[&str] = &[
    "Title",
    "Subtitle",
    "Version",
    "Artist",
    "Album",
    "Album artist",
    "Track",
    "Disc",
    "Date",
    "Genre",
];
/// What:
///     `FILE_ORDER: &[&str]` is the D188 display order of the File group's tag rows,
///     after the app-supplied size and dates and after picture rows.
/// Why:
///     The encoder tags stand below the pictures in a fixed order regardless of tag occurrence order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FILE_ORDER = ['Encoder', 'Encoder settings', 'Encoded by'] as const;
/// ```
pub(crate) const FILE_ORDER: &[&str] = &["Encoder", "Encoder settings", "Encoded by"];
/// What:
///     `PEOPLE_ORDER: &[&str]` is the D188 display order of the People group's rows,
///     from Composer through Engineer.
/// Why:
///     People roles come from many tag kinds and must appear in the order the dialog documents.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PEOPLE_ORDER = ['Composer', 'Lyricist', ... , 'Engineer'] as const;
/// ```
pub(crate) const PEOPLE_ORDER: &[&str] = &[
    "Composer",
    "Lyricist",
    "Writer",
    "Arranger",
    "Conductor",
    "Ensemble",
    "Soloist",
    "Performer",
    "Remixer",
    "Producer",
    "Engineer",
];
/// What:
///     `RELEASE_ORDER: &[&str]` is the D188 display order of the Release group's rows,
///     from Work through Production studio.
/// Why:
///     Release tags share one group with a fixed order,
///     and unknown labels are placed after these known ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RELEASE_ORDER = ['Work', 'Movement', ... , 'Production studio'] as const;
/// ```
pub(crate) const RELEASE_ORDER: &[&str] = &[
    "Work",
    "Movement",
    "Part",
    "Volume",
    "TV season",
    "TV episode",
    "Label",
    "Catalog number",
    "Original date",
    "Original artist",
    "Original album",
    "Country",
    "Medium",
    "Type",
    "Copyright",
    "License",
    "Language",
    "Mood",
    "Tempo",
    "Key",
    "Grouping",
    "Rating",
    "Distributor",
    "Production studio",
];

/// What:
///     `Gathered` holds the rows gathered from the file's tags before they become `FactGroup`s.
///     Each section field is a `RowBag`,
///     the label-keyed row collector explained above;
///     there is one bag for the recording,
///     People,
///     Release,
///     levels,
///     comments,
///     File tags,
///     links and Other tags.
///     `pairs: Pairs` holds paired numbers and totals not yet made into rows.
///     `movement_names: Vec<String>` holds cleaned movement names found in any tag.
///     `Vec<T>` is a growable heap list;
///     its siblings `&[T]` and `[T; N]` borrow or fix the length.
///     `#[derive(Default)]` generates an empty value for every field.
/// Why:
///     Sorting tags into one bag per D188 section keeps each section's order local.
///     The paired numbers need a separate collector.
///     The number and its total may come from different tags.
///     Movement names are collected apart because several release tags can name one movement,
///     and the Movement row combines them with the movement pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Gathered = {
///   recording: RowBag; people: RowBag; release: RowBag; levels: RowBag;
///   comments: RowBag; links: RowBag; fileTags: RowBag; other: RowBag;
///   pairs: Pairs; movementNames: string[];
/// };
/// ```
#[derive(Default)]
pub(crate) struct Gathered {
    /// What:
    ///     `recording: RowBag` collects the recording's own rows,
    ///     such as Title and Artist.
    /// Why:
    ///     These rows stand at the top of the dialog in `RECORDING_ORDER`.
    pub(crate) recording: RowBag,
    /// What:
    ///     `people: RowBag` collects the People group's rows.
    /// Why:
    ///     People roles share one heading and `PEOPLE_ORDER`.
    pub(crate) people: RowBag,
    /// What:
    ///     `release: RowBag` collects the Release group's rows.
    /// Why:
    ///     Release tags share one heading and `RELEASE_ORDER`.
    pub(crate) release: RowBag,
    /// What:
    ///     `levels: RowBag` collects levels written in the file,
    ///     such as ReplayGain.
    /// Why:
    ///     D188 shows those levels in their own group and does not use them for playback.
    pub(crate) levels: RowBag,
    /// What:
    ///     `comments: RowBag` collects comments and lyrics rows.
    /// Why:
    ///     Those texts stand below their labels over the full dialog width.
    pub(crate) comments: RowBag,
    /// What:
    ///     `links: RowBag` collects links and numbers rows.
    /// Why:
    ///     URLs and counters belong in their D188 group near the bottom.
    pub(crate) links: RowBag,
    /// What:
    ///     `file_tags: RowBag` collects the File group's tag rows,
    ///     such as Encoder.
    /// Why:
    ///     The File group combines app-supplied size and dates,
    ///     picture rows and these tag rows in one list.
    pub(crate) file_tags: RowBag,
    /// What:
    ///     `other: RowBag` collects tags that matched no standard kind and any raw fallback rows.
    /// Why:
    ///     File details shows every tag the file holds,
    ///     and unknown tags stay under their original spelling.
    pub(crate) other: RowBag,
    /// What:
    ///     `pairs: Pairs` gathers track numbers and totals,
    ///     disc numbers and totals,
    ///     movement numbers and totals,
    ///     and the other paired release numbers.
    /// Why:
    ///     A number and its total can arrive in separate tags,
    ///     so they wait here until every record has been placed.
    pairs: Pairs,
    /// What:
    ///     `movement_names: Vec<String>` keeps distinct cleaned movement names found in any tag.
    /// Why:
    ///     Several tags can name the same movement,
    ///     and the final Movement row joins the names with the movement pair value.
    movement_names: Vec<String>,
}

/// What:
///     `gather_tags` sorts every tag record into its section and its pair,
///     date or plain row.
///     `records: &[TagRecord]` is the borrowed list of all raw tag records.
///     It returns the `Gathered` bags and pair collector.
/// Why:
///     ID3v1 is the oldest and least detailed tag format,
///     so its records are placed in a second pass and fill only labels that no other tag filled.
///     Both passes walk the records in file order,
///     which keeps duplicate values in the order the file gave them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gatherTags(records: TagRecord[]): Gathered {
///   const gathered = emptyGathered();
///   for (const record of records) if (!record.fromId3v1) placeRecord(gathered, record);
///   for (const record of records) if (record.fromId3v1) placeId3v1Record(gathered, record);
///   gathered.pairs.addRows(gathered.recording, gathered.release);
///   return gathered;
/// }
/// ```
pub(crate) fn gather_tags(records: &[TagRecord]) -> Gathered {
    // Start with empty row bags, no pairs and no movement names.
    let mut gathered = Gathered::default();
    // Place every modern tag first so ID3v1 can never claim a label they filled.
    for record in records.iter() {
        if !record.from_id3v1 {
            place_record(&mut gathered, record);
        }
    }
    // Then let ID3v1 fill only labels that are still absent.
    for record in records.iter() {
        if record.from_id3v1 {
            place_id3v1_record(&mut gathered, record);
        }
    }
    // Turn the collected paired numbers into Track,
    // Disc and the release pair rows.
    gathered
        .pairs
        .add_rows(&mut gathered.recording, &mut gathered.release);
    // Return the filled bags and movement names for row finalization.
    return gathered;
}

/// What:
///     `place_record` places one non-ID3v1 record into its row.
///     `gathered` is the growing collection of bags.
///     `record` is the borrowed tag record to place.
/// Why:
///     A record whose key matched no standard tag goes to Other tags under its raw key.
///     A known standard tag resolves to one entry from the shared table,
///     and that entry supplies the label,
///     section and value formatting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function placeRecord(gathered: Gathered, record: TagRecord): void {
///   if (!record.standard) { gathered.other.addValue(record.rawKey, record.rawText, false); return; }
///   applyEntry(gathered, standardTagEntry(record.standard), record.rawText);
/// }
/// ```
fn place_record(
    gathered: &mut Gathered,
    record: &TagRecord,
) {
    // A record with no standard meaning stays in Other tags under its original key.
    let Some(standard) = record.standard.as_ref() else {
        gathered
            .other
            .add_value(&record.raw_key, &record.raw_text, false);
        return;
    };
    // Resolve the standard tag kind through the one shared table.
    let found = standard_tag_entry(standard);
    // Apply the resolved entry to its pair, date or plain row.
    apply_entry(gathered, found, &record.raw_text);
}

/// What:
///     `place_id3v1_record` places one ID3v1 record only when no other tag filled its label.
///     `gathered` is the collection so far,
///     already holding every modern tag.
///     `record` is the borrowed ID3v1 record.
/// Why:
///     ID3v1 fields are fixed-width and least detailed,
///     so they must never overwrite a modern title or artist.
///     An unknown ID3v1 key also goes to Other tags only when that label is still absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function placeId3v1Record(gathered: Gathered, record: TagRecord): void {
///   if (!record.standard) {
///     if (!gathered.other.hasLabel(record.rawKey)) gathered.other.addValue(record.rawKey, record.rawText, false);
///     return;
///   }
///   const found = standardTagEntry(record.standard);
///   if (!entryIsFilled(gathered, found)) applyEntry(gathered, found, record.rawText);
/// }
/// ```
fn place_id3v1_record(
    gathered: &mut Gathered,
    record: &TagRecord,
) {
    // An unknown ID3v1 key fills an Other tags label only when that label is not already present.
    let Some(standard) = record.standard.as_ref() else {
        if !gathered.other.has_label(&record.raw_key) {
            gathered
                .other
                .add_value(&record.raw_key, &record.raw_text, false);
        }
        return;
    };
    // Resolve the standard entry and test whether another tag already filled its row.
    let found = standard_tag_entry(standard);
    if !entry_is_filled(gathered, &found) {
        // Only an empty row accepts the ID3v1 value.
        apply_entry(gathered, found, &record.raw_text);
    }
}

/// What:
///     `entry_is_filled` says whether another tag already filled the row a standard entry names.
///     `gathered` is the collection so far and `entry` is the resolved standard entry.
/// Why:
///     A row can live in a paired number collector,
///     a ranked date row or a plain section bag.
///     Each location answers "filled" differently,
///     so this function chooses the right test by the entry's part and section.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entryIsFilled(gathered: Gathered, entry: StandardEntry): boolean {
///   if (gathered.pairs.filled(entry.part)) return true;
///   switch (entry.part.kind) {
///     case 'date': return gathered.recording.hasLabel(entry.label);
///     case 'originalDate': return gathered.release.hasLabel(entry.label);
///     case 'plain': return plainIsFilled(gathered, entry);
///     default: return false;
///   }
/// }
/// ```
fn entry_is_filled(
    gathered: &Gathered,
    entry: &StandardEntry,
) -> bool {
    // A paired track or disc number that already has a number or a total counts as filled.
    if gathered.pairs.filled(&entry.part) {
        return true;
    }
    // `match` selects the check for the entry's value part.
    return match entry.part {
        // A date row lives in the recording bag.
        Part::Date {
            ..
        } => gathered.recording.has_label(entry.label),
        // An original date row lives in the release bag.
        Part::OriginalDate {
            ..
        } => gathered.release.has_label(entry.label),
        // A plain value lives in the bag of its section.
        Part::Plain => plain_is_filled(gathered, entry),
        // A pure pair side was already handled by the pair check above.
        _ => false,
    };
}

/// What:
///     `plain_is_filled` says whether a plain label already has a row or value.
///     `gathered` is the collection and `entry` is the resolved plain standard entry.
/// Why:
///     Most plain rows live in the bag of their section,
///     but movement names are collected in a separate list so several tags can combine into one row.
///     Checking that list before the Release bag keeps an ID3v1 movement from adding a duplicate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function plainIsFilled(gathered: Gathered, entry: StandardEntry): boolean {
///   if (entry.section === 'Release' && entry.label === 'Movement name') return gathered.movementNames.length > 0;
///   return bagForSection(gathered, entry.section).hasLabel(entry.label);
/// }
/// ```
fn plain_is_filled(
    gathered: &Gathered,
    entry: &StandardEntry,
) -> bool {
    // Movement names have their own list rather than a plain Release row.
    if entry.section == Section::Release && entry.label == "Movement name" {
        return !gathered.movement_names.is_empty();
    }
    // Every other plain label lives in its section's bag.
    return bag_for_section(gathered, entry.section).has_label(entry.label);
}

/// What:
///     `bag_for_section` borrows the row bag of one D188 section.
///     `gathered` is the collection and `section` names the section.
///     It returns a shared read-only reference to that bag.
/// Why:
///     Both the filled check and the row placement need the same mapping from section to bag.
///     One function keeps that mapping from drifting between them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function bagForSection(gathered: Gathered, section: Section): RowBag {
///   return SECTION_BAGS[section];
/// }
/// ```
fn bag_for_section(
    gathered: &Gathered,
    section: Section,
) -> &RowBag {
    // `match` must list every Section variant so a new section cannot be forgotten.
    return match section {
        Section::Recording => &gathered.recording,
        Section::File => &gathered.file_tags,
        Section::People => &gathered.people,
        Section::Release => &gathered.release,
        Section::WrittenLevels => &gathered.levels,
        Section::Comments => &gathered.comments,
        Section::Links => &gathered.links,
        Section::Other => &gathered.other,
    };
}

/// What:
///     `apply_entry` applies one resolved standard entry to its pair,
///     date or plain row.
///     `gathered` is the collection,
///     `entry` is the resolved entry,
///     and `raw_text` is the original tag text used when the entry has no formatted value.
/// Why:
///     Some standard tags are one side of a paired number,
///     some are ranked dates where the most exact wins,
///     and the rest are plain text rows.
///     A pair side returns after being pushed into the pair collector.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyEntry(gathered: Gathered, entry: StandardEntry, rawText: string): void {
///   if (gathered.pairs.push(entry.part, entry.value)) return;
///   switch (entry.part.kind) {
///     case 'date': gathered.recording.addRanked(entry.label, entry.value, entry.part.rank); break;
///     case 'originalDate': gathered.release.addRanked(entry.label, entry.value, entry.part.rank); break;
///     case 'plain': placePlain(gathered, entry, rawText); break;
///     default: break;
///   }
/// }
/// ```
fn apply_entry(
    gathered: &mut Gathered,
    entry: StandardEntry,
    raw_text: &str,
) {
    // A pair side goes into the pair collector; `push` returns true when it accepted the part.
    if gathered.pairs.push(entry.part, &entry.value) {
        return;
    }
    // `match` selects the non-pair placement by the entry's part.
    match entry.part {
        // A recording date keeps only the most exact rank's values.
        Part::Date {
            rank,
        } => gathered
            .recording
            .add_ranked(entry.label, &entry.value, rank),
        // An original date goes to the Release group with the same ranked rule.
        Part::OriginalDate {
            rank,
        } => gathered.release.add_ranked(entry.label, &entry.value, rank),
        // A plain value goes to its section's bag or the movement list.
        Part::Plain => place_plain(gathered, entry, raw_text),
        // A pure pair side was already handled by the pair push above.
        _ => return,
    }
}

/// What:
///     `place_plain` places a plain tag value into the row bag of its section.
///     `gathered` is the collection,
///     `entry` is the resolved entry,
///     and `raw_text` is the original tag text used when the entry's formatted value is empty.
/// Why:
///     Most standard entries format their value,
///     but some keep the raw text when the table has no fixed words for it.
///     Movement names are collected in their own list so several tags can join into one Movement row.
///     Every other plain value is added under its label with the entry's below-label flag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function placePlain(gathered: Gathered, entry: StandardEntry, rawText: string): void {
///   const value = entry.value === '' ? rawText : entry.value;
///   if (entry.section === 'Release' && entry.label === 'Movement name') {
///     pushUnique(gathered.movementNames, cleanText(value));
///     return;
///   }
///   const bag = mutableBagForSection(gathered, entry.section);
///   bag.addValue(entry.label, value, entry.standsBelow);
/// }
/// ```
fn place_plain(
    gathered: &mut Gathered,
    entry: StandardEntry,
    raw_text: &str,
) {
    // Use the entry's formatted value when it has one, otherwise keep the file's raw text.
    let value = if entry.value.is_empty() {
        raw_text
    } else {
        entry.value.as_str()
    };
    // Movement names join several tags into one row later, so they go to their own unique list.
    if entry.section == Section::Release && entry.label == "Movement name" {
        push_unique(&mut gathered.movement_names, &clean_text(value));
        return;
    }
    // Choose the mutable bag for this entry's D188 section.
    let bag = match entry.section {
        Section::Recording => &mut gathered.recording,
        Section::File => &mut gathered.file_tags,
        Section::People => &mut gathered.people,
        Section::Release => &mut gathered.release,
        Section::WrittenLevels => &mut gathered.levels,
        Section::Comments => &mut gathered.comments,
        Section::Links => &mut gathered.links,
        Section::Other => &mut gathered.other,
    };
    // Add the value under its display label, keeping the entry's below-label layout flag.
    bag.add_value(entry.label, value, entry.stands_below);
}

/// What:
///     `push_unique` pushes a cleaned value once into a list.
///     `values: &mut Vec<String>` is the mutable list to extend.
///     `value: &str` is the borrowed text to clean and check.
/// Why:
///     Movement names can arrive from several tags,
///     and a duplicate name must not appear twice in the joined Movement row.
///     An empty value after cleaning would add nothing,
///     so it is skipped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pushUnique(values: string[], value: string): void {
///   const cleaned = cleanText(value);
///   if (cleaned !== '' && !values.includes(cleaned)) values.push(cleaned);
/// }
/// ```
fn push_unique(
    values: &mut Vec<String>,
    value: &str,
) {
    // Clean control characters and normalize line endings before comparing.
    let cleaned = clean_text(value);
    // Add the value only when it is non-empty and not already in the list.
    if !cleaned.is_empty() && !values.contains(&cleaned) {
        values.push(cleaned);
    }
}

/// What:
///     `compare_release_rows` orders two Release rows by the D188 display order.
///     `left` and `right` are the borrowed rows to compare.
///     It returns the standard ordering value that `sort_by` expects.
/// Why:
///     The last Movement row is appended after the Release rows are built,
///     so the list must be sorted again to place Movement in its documented position.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compareReleaseRows(left: FactRow, right: FactRow): number {
///   return releaseRank(left.label) - releaseRank(right.label);
/// }
/// ```
fn compare_release_rows(
    left: &FactRow,
    right: &FactRow,
) -> std::cmp::Ordering {
    // Compare the numeric ranks of both labels.
    return release_rank(&left.label).cmp(&release_rank(&right.label));
}

/// What:
///     `release_rank` finds one Release label's position in `RELEASE_ORDER`,
///     putting unknown labels after every known one.
///     `label: &str` is the borrowed row label.
/// Why:
///     Unknown Release labels must still appear in the Release group,
///     just after the documented order,
///     and a linear scan over the short fixed list is cheaper than building a map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function releaseRank(label: string): number {
///   const index = RELEASE_ORDER.indexOf(label);
///   return index === -1 ? RELEASE_ORDER.length : index;
/// }
/// ```
fn release_rank(label: &str) -> usize {
    // Walk the fixed order from the first entry.
    let mut index = 0;
    while index < RELEASE_ORDER.len() {
        // Return the index of the first matching label.
        if RELEASE_ORDER[index] == label {
            return index;
        }
        index += 1;
    }
    // An unknown label ranks after all known entries.
    return RELEASE_ORDER.len();
}

/// What:
///     `take_release_rows` builds the finished Release rows,
///     including the Movement row from collected movement names and the movement pair.
///     `gathered` is the collected bags,
///     taken mutably so its Release bag and movement names can be moved out.
///     It returns the Release rows in D188 order.
/// Why:
///     The Movement row is not one tag but a combination of movement names from several tags
///     and the movement number and total.
///     It is added after the other Release rows,
///     and then the list is sorted so Movement sits in its documented place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeReleaseRows(gathered: Gathered): FactRow[] {
///   const rows = gathered.release.intoRows(RELEASE_ORDER);
///   const names = gathered.movementNames.map(cleanText);
///   const pair = gathered.pairs.movementText();
///   const movement = combine(names, pair);
///   if (movement !== undefined) {
///     rows.push({ label: 'Movement', value: movement, standsBelowItsLabel: false });
///     rows.sort(compareReleaseRows);
///   }
///   return rows;
/// }
/// ```
pub(crate) fn take_release_rows(gathered: &mut Gathered) -> Vec<FactRow> {
    // `std::mem::take` moves the Release bag out and leaves an empty default bag behind.
    let mut rows: Vec<FactRow> = std::mem::take(&mut gathered.release).into_rows(RELEASE_ORDER);
    // Clean each collected movement name into a fresh owned list.
    let mut names: Vec<String> = Vec::new();
    for name in gathered.movement_names.iter() {
        names.push(clean_text(name));
    }
    // Build the pair value from the movement number and total when either exists.
    let pair = gathered.pairs.movement_text();
    // Combine the names and the pair into the Movement row value.
    let movement_value = match (names.is_empty(), pair) {
        // No names and no pair means no Movement row.
        (true, None) => None,
        // Only a pair value means the row shows that value.
        (true, Some(pair_value)) => Some(pair_value),
        // Only names means the row joins the names with a semicolon and space.
        (false, None) => Some(names.join("; ")),
        // Both exist: append the pair value after the names.
        (false, Some(pair_value)) => {
            let mut parts = names;
            parts.push(pair_value);
            Some(parts.join("; "))
        }
    };
    // Add the Movement row only when there is a value to show.
    if let Some(value) = movement_value {
        rows.push(FactRow {
            label: "Movement".to_string(),
            value,
            stands_below_its_label: false,
        });
        // Re-sort so Movement sits at its documented Release position.
        rows.sort_by(compare_release_rows);
    }
    // The ordering step adds these rows to the Release group as they stand.
    return rows;
}
