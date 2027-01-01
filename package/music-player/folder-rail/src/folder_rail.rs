//! Rail model for the folder picker:
//!  one section per writing system present in the library (D28).
//!
//! What:
//!  `rail_for` files folder names into the rail's sections and cells,
//!  and `script_of` decides the writing system of one name.
//! Why:
//!  the desktop and Android apps used to keep this model twice;
//!  one crate gives both the same answers,
//!  with accented Latin leading letters under their plain letter (D216)
//!  and no sub-letter segmentation (D3 and D17).

/// Hash map used to group rail entries by key.
use std::collections::HashMap;

/// What:
///      `use search_core::folder_rail::collation_key;` brings the shared collation key.
/// Why:
///      The folder rail sorts cell labels with the same key Search uses,
///  so both call the crate's one function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { collationKey } from "search_core/folder_rail";
/// ```
use search_core::folder_rail::collation_key;

/// What:
///      `use crate::latin_initial::folded_latin_initial;` brings the accented-Latin folding rule.
/// Why:
///      a leading accented Latin letter shares its plain letter's cell (D216),
///  and the rail and loose-track letter pages call one folding function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { foldedLatinInitial } from "./latin_initial";
/// ```
use crate::latin_initial::folded_latin_initial;

/// What:
///      `const KANJI_LABEL: &str = "漢";`.
///  The cell for Japanese names whose first character sits in no kana row.
/// Why:
///       Kanji and other unlisted Japanese characters share one cell,
///  as the JS model does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KANJI_LABEL = "漢";
/// ```
const KANJI_LABEL: &str = "漢";

/// What:
///      `const KANA_ROWS: [(&str, &str); 10]`.
///  Each gojuon row label paired with the hiragana and katakana characters it covers,
///  including small,
///  voiced and prolonged forms.
/// Why:
///       Japanese names are bucketed by row rather than by character,
///  exactly as the JS table does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KANA_ROWS: [string, string][] = [["あ", "あいうえおアイウエオぁぃぅぇぉァィゥェォ"], /* ... */];
/// ```
const KANA_ROWS: [(&str, &str); 10] = [
    ("あ", "あいうえおアイウエオぁぃぅぇぉァィゥェォ"),
    ("か", "かきくけこカキクケコがぎぐげごガギグゲゴ"),
    ("さ", "さしすせそサシスセソざじずぜぞザジズゼゾ"),
    ("た", "たちつてとタチツテトだぢづでどダヂヅデドっッ"),
    ("な", "なにぬねのナニヌネノ"),
    (
        "は",
        "はひふへほハヒフヘホばびぶべぼバビブベボぱぴぷぺぽパピプペポ",
    ),
    ("ま", "まみむめもマミムメモ"),
    ("や", "やゆよヤユヨゃゅょャュョ"),
    ("ら", "らりるれろラリルレロ"),
    ("わ", "わをんワヲンー"),
];

/// What:
///      `pub enum RailScript`.
///  The six writing systems that can own a section,
///  in the order the rail shows them.
/// Why:
///       The declaration order is the section order,
///  and `id` prefixes each cell key.
///  UniFFI exports it as the Kotlin enum `RailScript` when the `uniffi` feature is on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RailScript = "latin" | "jpn" | "cyrl" | "grek" | "hang" | "other";
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
pub enum RailScript {
    /// Latin letters,
    ///  bucketed by their uppercased first character.
    Latin,
    /// Kana rows plus one kanji cell.
    Japanese,
    /// Cyrillic letters,
    ///  bucketed by their uppercased first character.
    Cyrillic,
    /// Greek letters,
    ///  bucketed by their uppercased first character.
    Greek,
    /// Hangul syllables,
    ///  with one cell per first syllable.
    Hangul,
    /// Digits,
    ///  symbols,
    ///  and every script the rail does not model.
    Other,
}

/// What:
///      `const ALL_SCRIPTS: [RailScript; 6]`,
///  the sections in rail order.
/// Why:
///       The rail walks this list,
///  so absent writing systems are skipped in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ALL_SCRIPTS = ["latin", "jpn", "cyrl", "grek", "hang", "other"] as const;
/// ```
const ALL_SCRIPTS: [RailScript; 6] = [
    RailScript::Latin,
    RailScript::Japanese,
    RailScript::Cyrillic,
    RailScript::Greek,
    RailScript::Hangul,
    RailScript::Other,
];

/// Methods of `RailScript`.
impl RailScript {
    /// What:
    ///      `pub fn id(self) -> &'static str`.
    ///  The stable identifier used as the prefix of every cell key.
    /// Why:
    ///       Cell keys must not change when a label glyph changes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const id = (script: RailScript) => script;
    /// ```
    pub fn id(self) -> &'static str {
        return match self {
            RailScript::Latin => "latin",
            RailScript::Japanese => "jpn",
            RailScript::Cyrillic => "cyrl",
            RailScript::Greek => "grek",
            RailScript::Hangul => "hang",
            RailScript::Other => "other",
        };
    }

    /// What:
    ///      `pub fn label(self) -> &'static str`.
    ///  The single glyph shown as the section label.
    /// Why:
    ///       Each label uses the script's own letter,
    ///  so the rail reads naturally.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const SCRIPT_LABEL = { latin: "A", jpn: "あ", cyrl: "А", grek: "Α", hang: "가", other: "#" };
    /// ```
    pub fn label(self) -> &'static str {
        return match self {
            RailScript::Latin => "A",
            RailScript::Japanese => "あ",
            RailScript::Cyrillic => "А",
            RailScript::Greek => "Α",
            RailScript::Hangul => "가",
            RailScript::Other => "#",
        };
    }
}

/// What:
///      `pub struct RailCell { key, label, names }`.
///  One rail button and the folder names it leads to,
///  in input order.
/// Why:
///       The picker needs a stable key,
///  a glyph to show,
///  and the names to list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RailCell = { key: string; label: string; names: string[] };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RailCell {
    /// Unique key made from the script id and the label.
    pub key: String,
    /// Glyph shown on the rail button.
    pub label: String,
    /// Folder names in library order that fall into this cell.
    pub names: Vec<String>,
}

/// What:
///      `pub struct RailSection { script, label, cells }`.
///  One writing-system section of the rail.
/// Why:
///       Sections are separated by a hairline,
///  so each carries its own label and cells.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RailSection = { script: RailScript; label: string; cells: RailCell[] };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RailSection {
    /// Writing system this section represents.
    pub script: RailScript,
    /// Glyph shown as the section label.
    pub label: String,
    /// Cells of this section,
    ///  sorted by collation key of their label.
    pub cells: Vec<RailCell>,
}

/// What:
///      `pub fn script_of(name: &str) -> RailScript`.
///  Picks the writing system from the first character.
///  An empty name is OTHER.
/// Why:
///       Each name must land in exactly one section,
///  and the empty string has no first character.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scriptOf(name: string): string { /* first code point range checks */ }
/// ```
pub fn script_of(name: &str) -> RailScript {
    return match name.chars().next() {
        Some(first) => script_of_char(first),
        None => RailScript::Other,
    };
}

/// What:
///      `fn script_of_char(first: char) -> RailScript`.
///  The range table that `script_of` uses.
/// Why:
///       The ranges mirror the JS `scriptOf` and the Kotlin `isLatin` and `isJapanese` helpers,
///  and accented Latin letters above that range fold to a plain base too (D216).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isLatin = (c: string) => /[A-Za-zÀ-ɏ]/.test(c) || foldedLatinInitial(c) !== null;
/// ```
fn script_of_char(first: char) -> RailScript {
    // What:     `first.is_ascii_alphabetic()` answers a plain A to Z or a to z letter without decomposing it.
    // Why:      those letters make up most libraries and always file under Latin.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (/[A-Za-z]/.test(first)) return "latin";
    // ```
    if first.is_ascii_alphabetic() {
        return RailScript::Latin;
    }
    // What:     `('À'..='ɏ').contains(&first)` catches the accented Latin block without decomposing it.
    // Why:      those letters are Latin whether or not they have a plain base such as Ø.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (/[À-ɏ]/.test(first)) return "latin";
    // ```
    if ('À'..='ɏ').contains(&first) {
        return RailScript::Latin;
    }
    // What:     the Japanese, Cyrillic, Greek and Hangul range tests run before the decomposition fallback.
    // Why:      none of their characters decomposes to an ASCII base with a mark,
    //           and skipping the decomposition keeps every non-Latin name cheap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (/[぀-ヿ一-鿿ｦ-ﾝ]/.test(first)) return "jpn";
    // if (/[Ѐ-ӿ]/.test(first)) return "cyrl";
    // if (/[Ͱ-Ͽ]/.test(first)) return "grek";
    // if (/[가-힯]/.test(first)) return "hang";
    // ```
    if ('぀'..='ヿ').contains(&first)
        || ('一'..='鿿').contains(&first)
        || ('ｦ'..='ﾝ').contains(&first)
    {
        return RailScript::Japanese;
    }
    if ('Ѐ'..='ӿ').contains(&first) {
        return RailScript::Cyrillic;
    }
    if ('Ͱ'..='Ͽ').contains(&first) {
        return RailScript::Greek;
    }
    if ('가'..='힯').contains(&first) {
        return RailScript::Hangul;
    }
    // What:     `folded_latin_initial(first).is_some()` catches accented Latin letters above the Latin block
    //           whose canonical decomposition starts with an ASCII letter and carries a mark.
    // Why:      composed Vietnamese such as Ế belongs under its plain Latin letter (D216).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (foldedLatinInitial(first) !== null) return "latin";
    // return "other";
    // ```
    if folded_latin_initial(first).is_some() {
        return RailScript::Latin;
    }
    return RailScript::Other;
}

/// What:
///      `fn kana_row_label_for(first: char) -> Option<&'static str>`.
///  The kana row whose characters include the first character,
///  or `None`.
/// Why:
///       `None` lets the caller fall back to the kanji cell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const kanaRowLabelFor = (first: string) => KANA_ROWS.find(([, chars]) => chars.includes(first))?.[0];
/// ```
fn kana_row_label_for(first: char) -> Option<&'static str> {
    for row in &KANA_ROWS {
        if row.1.contains(first) {
            return Some(row.0);
        }
    }
    return None;
}

/// What:
///      `fn uppercase_first(first: char) -> String`.
///  The first character,
///  uppercased with Unicode rules,
///  so `ß` becomes `SS`.
/// Why:
///       Latin,
///  Cyrillic,
///  Greek and Hangul cells use the uppercased first character.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const upper = (first: string) => first.toUpperCase();
/// ```
fn uppercase_first(first: char) -> String {
    return first.to_uppercase().collect();
}

/// What:
///      `fn latin_cell_label(first: char) -> String`.
///  Chooses the Latin cell label of one name,
///  folding an accented leading letter to its plain base before uppercasing.
/// Why:
///       A folder named `Émilie Simon` stands under `E` (D216),
///  while `Øystein` keeps `Ø` because that letter has no plain base.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function latinCellLabel(first: string): string {
///   return (foldedLatinInitial(first) ?? first).toUpperCase();
/// }
/// ```
fn latin_cell_label(first: char) -> String {
    // What:     `folded_latin_initial(first).unwrap_or(first)` keeps the folded base,
    //           or the original character when it has none.
    // Why:      `Ø`, `Æ` and `ß` are distinct letters and stay as they are.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const base = foldedLatinInitial(first) ?? first;
    // ```
    let base: char = folded_latin_initial(first).unwrap_or(first);
    return base.to_uppercase().collect();
}

/// What:
///      `fn cell_label_for(first: char, script: RailScript) -> String`.
///  Chooses the cell label for one name from its first character.
/// Why:
///       Each writing system buckets names differently,
///  and this is the only place that decides it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cellLabelFor(first: string, script: string): string {
///   if (script === "jpn") return kanaRowLabelFor(first) ?? "漢";
///   if (script === "other") return "#";
///   if (script === "latin") return latinCellLabel(first);
///   return first.toUpperCase();
/// }
/// ```
fn cell_label_for(
    first: char,
    script: RailScript,
) -> String {
    return match script {
        RailScript::Latin => latin_cell_label(first),
        RailScript::Cyrillic | RailScript::Greek | RailScript::Hangul => uppercase_first(first),
        RailScript::Japanese => kana_row_label_for(first).unwrap_or(KANJI_LABEL).to_string(),
        RailScript::Other => script.label().to_string(),
    };
}

/// What:
///      `pub(crate) struct RailCellIndices { key, label, name_indices }`.
///  One rail cell whose folder names are positions in the caller's input list.
/// Why:
///       Android's generated bindings need the section and cell model without a second copy of every folder name;
///  positions let the caller look its own names up after the one call that builds the rail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RailCellIndices = { key: string; label: string; nameIndices: number[] };
/// ```
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct RailCellIndices {
    /// Unique key made from the script id and the label.
    pub key: String,
    /// Glyph shown on the rail button.
    pub label: String,
    /// Positions of the names in the input list,
    ///  in input order.
    pub name_indices: Vec<u32>,
}

/// What:
///      `pub(crate) struct RailSectionIndices { script, label, cells }`.
///  One writing-system section whose cells hold name positions instead of owned names.
/// Why:
///       Both the desktop `rail_for` and the Android UniFFI surface read this one grouped rail;
///  only the desktop caller materializes the owned names its records carry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RailSectionIndices = { script: RailScript; label: string; cells: RailCellIndices[] };
/// ```
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct RailSectionIndices {
    /// Writing system this section represents.
    pub script: RailScript,
    /// Glyph shown as the section label.
    pub label: String,
    /// Cells of this section,
    ///  sorted by collation key of their label.
    pub cells: Vec<RailCellIndices>,
}

/// What:
///      `fn script_order_index(script: RailScript) -> usize`.
///  The position of one writing system in the fixed rail order.
/// Why:
///       One pass over the names files each name into an array slot for its script,
///  and the slot number is that script's order among the sections.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scriptOrderIndex = (script: RailScript) => ["latin", "jpn", "cyrl", "grek", "hang", "other"].indexOf(script);
/// ```
fn script_order_index(script: RailScript) -> usize {
    return match script {
        RailScript::Latin => 0,
        RailScript::Japanese => 1,
        RailScript::Cyrillic => 2,
        RailScript::Greek => 3,
        RailScript::Hangul => 4,
        RailScript::Other => 5,
    };
}

/// What:
///      `pub(crate) fn rail_indices_for_initials(initials: &str) -> Vec<RailSectionIndices>`.
///  Builds the folder rail from one leading Unicode scalar per folder name.
/// Why:
///       Android can send every folder's first character in one string,
///  so the rail crosses the boundary once without copying all the folder names;
///  the crate still decides every script and cell label from those leading characters.
///  The sort is stable,
///  so labels whose keys tie keep the order in which they first appeared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function railIndicesForInitials(initials: string): RailSectionIndices[] { /* group chars by script and label */ }
/// ```
#[cfg(feature = "uniffi")]
pub(crate) fn rail_indices_for_initials(initials: &str) -> Vec<RailSectionIndices> {
    // What:     `initials.chars()` yields one leading character for each folder name in input order.
    // Why:      each character occupies one position, so cell members stay positions in the caller's list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const characters = [...initials];
    // ```
    return rail_indices_from_initials(initials.chars());
}

/// What:
///      `fn rail_indices_from_initials<I: Iterator<Item = char>>(initials: I) -> Vec<RailSectionIndices>`.
///  Groups one leading character per folder name into the rail's sections and cells.
/// Why:
///       Desktop name slices and Android's packed initials share one grouping,
///  and a position in the iteration is that folder's position in the caller's list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function railIndicesFromInitials(initials: Iterable<string>): RailSectionIndices[] { /* group */ }
/// ```
fn rail_indices_from_initials<I: Iterator<Item = char>>(initials: I) -> Vec<RailSectionIndices> {
    // What:     `[Vec<(String, Vec<u32>)>; 6]` is an array with one list of cell groups per writing system;
    //           each group holds its label and the input positions of its names.
    // Why:      one pass over the initials groups every name straight into its script's cell.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const groupsByScript: [string, number[]][][] = [[], [], [], [], [], []];
    // ```
    let mut groups_by_script: [Vec<(String, Vec<u32>)>; 6] =
        std::array::from_fn(|_| return Vec::new());
    // What:     `[HashMap<String, usize>; 6]` maps each script's cell labels to their group position.
    // Why:      two different leading characters can share a cell,
    //           so each new label searches only the small label table of its own script.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const labelPositions: Map<string, number>[] = [[], [], [], [], [], []];
    // ```
    let mut label_positions: [HashMap<String, usize>; 6] =
        std::array::from_fn(|_| return HashMap::new());
    // What:     `ascii_groups` is a direct table from an ASCII leading character to its script slot and group position.
    // Why:      most folder names start with an ASCII letter,
    //           so looking them up needs no hashing and repeats skip script detection and label lookup.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const asciiGroups: ([number, number] | null)[] = new Array(128).fill(null);
    // ```
    let mut ascii_groups: [Option<(usize, usize)>; 128] = [None; 128];
    // What:     `other_groups` lists each distinct non-ASCII leading character with its script slot and group position.
    // Why:      non-ASCII initials are few in a folder list,
    //           and a small linear list avoids hashing every one of them in this hot loop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const otherGroups: [string, number, number][] = [];
    // ```
    let mut other_groups: Vec<(char, usize, usize)> = Vec::new();
    for (at, first) in initials.enumerate() {
        // What:     `u32::try_from(at).unwrap_or(u32::MAX)` converts the list position to the 32-bit
        //           unsigned integer the Kotlin `UInt` list carries, saturating at its largest value.
        // Why:      a rail is far smaller than four billion names, so the conversion never saturates.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // number already holds this position
        // ```
        let position: u32 = u32::try_from(at).unwrap_or(u32::MAX);
        // What:     `known` is the `(slot, group_at)` pair already filed for this leading character, if any.
        // Why:      a repeated leading character appends its position without recomputing anything.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const known = first < 128 ? asciiGroups[first] : otherGroups.find((e) => e[0] === first);
        // ```
        let known: Option<(usize, usize)> = if first.is_ascii() {
            let index: usize = usize::try_from(u32::from(first)).unwrap_or(0);
            ascii_groups[index]
        } else {
            other_groups
                .iter()
                .find(|entry| return entry.0 == first)
                .map(|entry| return (entry.1, entry.2))
        };
        if let Some((slot, group_at)) = known {
            groups_by_script[slot][group_at].1.push(position);
            continue;
        }
        // What:     `script_of_char(first)` and `cell_label_for(first, script)` choose this new character's
        //           section and cell label.
        // Why:      the crate owns every script and label decision; this runs once per distinct character.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const script = scriptOf(first);
        // const label = cellLabelFor(first, script);
        // ```
        let script: RailScript = script_of_char(first);
        let label: String = cell_label_for(first, script);
        // What:     `slot` is this script's fixed position in the section order.
        // Why:      appending to that slot keeps the sections in rail order after grouping.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const slot = scriptOrderIndex(script);
        // ```
        let slot: usize = script_order_index(script);
        // What:     `group_at` is the cell group this character joins: the existing group for the same label,
        //           or a new group appended with that label.
        // Why:      different characters with one label share a cell in first-seen label order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let groupAt = labelPositions[slot].get(label);
        // if (groupAt === undefined) {
        //   groupAt = groupsByScript[slot].length;
        //   labelPositions[slot].set(label, groupAt);
        //   groupsByScript[slot].push([label, []]);
        // }
        // ```
        let group_at: usize = match label_positions[slot].get(&label) {
            Some(&existing) => existing,
            None => {
                let created: usize = groups_by_script[slot].len();
                label_positions[slot].insert(label.clone(), created);
                groups_by_script[slot].push((label, Vec::new()));
                created
            }
        };
        groups_by_script[slot][group_at].1.push(position);
        // What:     a new ASCII character goes into its table slot, and any other character joins `other_groups`.
        // Why:      later names with the same leading character skip script detection and label lookup.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (first < 128) asciiGroups[first] = [slot, groupAt]; else otherGroups.push([first, slot, groupAt]);
        // ```
        if first.is_ascii() {
            let index: usize = usize::try_from(u32::from(first)).unwrap_or(0);
            ascii_groups[index] = Some((slot, group_at));
        } else {
            other_groups.push((first, slot, group_at));
        }
    }
    let mut sections: Vec<RailSectionIndices> = Vec::new();
    for (slot, script) in ALL_SCRIPTS.iter().enumerate() {
        // What:     `std::mem::take(&mut groups_by_script[slot])` moves this script's cell groups out, leaving an empty
        //           list in the array slot.
        // Why:      sorting the groups by label needs owned groups, and this `slot` is the last use of its slot.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const groups = groupsByScript[slot]; groupsByScript[slot] = [];
        // ```
        let mut groups: Vec<(String, Vec<u32>)> = std::mem::take(&mut groups_by_script[slot]);
        if groups.is_empty() {
            continue;
        }
        // What:     `groups.sort_by_key(...)` sorts this section's cells by the collation key of their label.
        // Why:      the cells sort as Search ties do, and the stable sort keeps first-seen order for ties.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // groups.sort((a, b) => collationKey(a[0]).localeCompare(collationKey(b[0])));
        // ```
        groups.sort_by_key(|group| return collation_key(&group.0));
        let mut cells: Vec<RailCellIndices> = Vec::with_capacity(groups.len());
        for (label, name_indices) in groups {
            cells.push(RailCellIndices {
                key: format!("{}{label}", script.id()),
                label,
                name_indices,
            });
        }
        sections.push(RailSectionIndices {
            script: *script,
            label: script.label().to_string(),
            cells,
        });
    }
    return sections;
}

/// What:
///      `pub(crate) fn rail_indices_for<S: AsRef<str>>(names: &[S]) -> Vec<RailSectionIndices>`.
///  Builds the folder rail with each cell's names kept as positions in `names`.
/// Why:
///       The rail is built once for both apps;
///  returning positions lets Android keep the names it already holds instead of copying every one across the boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function railIndicesFor(names: string[]): RailSectionIndices[] { /* group by script and label, sort labels */ }
/// ```
pub(crate) fn rail_indices_for<S: AsRef<str>>(names: &[S]) -> Vec<RailSectionIndices> {
    // What:     `names.iter().map(|name| ...)` gives the leading character of each name in input order.
    // Why:      an empty name has no character and is filed like the catch-all placeholder,
    //           which lands in the same OTHER section and `#` cell.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return railIndicesFromInitials(names.map((name) => name.codePointAt(0) ?? 0));
    // ```
    return rail_indices_from_initials(names.iter().map(|name| {
        return name.as_ref().chars().next().unwrap_or('\0');
    }));
}

/// What:
///      `pub fn rail_for<S: AsRef<str>>(names: &[S]) -> Vec<RailSection>`.
///  Builds the folder picker rail:
///  one section per writing system present,
///  in the fixed rail order.
/// Why:
///       The rail adapts to the library,
///  so writing systems with no names get no section,
///  and the desktop records carry their own names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function railFor(names: string[]): RailSection[] { /* see buckets.js */ }
/// ```
pub fn rail_for<S: AsRef<str>>(names: &[S]) -> Vec<RailSection> {
    let indexed: Vec<RailSectionIndices> = rail_indices_for(names);
    let mut sections: Vec<RailSection> = Vec::with_capacity(indexed.len());
    for section in indexed {
        let mut cells: Vec<RailCell> = Vec::with_capacity(section.cells.len());
        for cell in section.cells {
            let mut cell_names: Vec<String> = Vec::with_capacity(cell.name_indices.len());
            for index in cell.name_indices {
                // What:     `usize::try_from(index).unwrap_or(0)` turns the stored position back into a list index.
                // Why:      `rail_indices_for` stored it from a valid input position.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const at = index;
                // ```
                let at: usize = usize::try_from(index).unwrap_or(0);
                // What:     `names[at].as_ref().to_string()` clones the name into an owned `String`.
                // Why:      the desktop `RailCell` owns its names after the input list goes away.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // cellNames.push(names[at]);
                // ```
                cell_names.push(names[at].as_ref().to_string());
            }
            cells.push(RailCell {
                key: cell.key,
                label: cell.label,
                names: cell_names,
            });
        }
        sections.push(RailSection {
            script: section.script,
            label: section.label,
            cells,
        });
    }
    return sections;
}

/// What:
///      `#[cfg(test)] #[path = "folder_rail_tests.rs"] mod tests;` declares a test-only submodule
///  whose code lives in the sibling file `folder_rail_tests.rs`.
/// Why:
///       Keep `folder_rail.rs` to production code,
///  with the tests beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // folderRail.unit.test.ts, run only by the test runner
/// ```
#[cfg(test)]
#[path = "folder_rail_tests.rs"]
mod tests;
