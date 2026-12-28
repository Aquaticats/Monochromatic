// What:     Parity tests for the shared crate's `SearchIndex`, pulled in by `#[cfg(test)] #[path = "search_index_tests.rs"]
//           mod tests;` at the bottom of `search_index.rs`. The replaced matcher, kept as `search_results::oracle`, answers every query
//           on the same library, and the two answers must be equal: tier, kind, name, library index, count, the
//           truncated flag and the highlight ranges. Libraries are fixed hostile lists and seeded random ones, queries
//           are fixed hostile texts and random ones, and every random library is also built from random batch splits
//           with queries asked between the splits, because Search must be exact while a scan appends.
// Why:      D112 moves Search off the old matcher; these tests are what keeps the visible behavior unchanged.
use super::*;
use crate::search_index_batch::prepare_batch;
use crate::search_results::oracle::oracle_search_library;
use crate::search_results::{
    SEARCH_RESULT_LIMIT,
    SearchResultKind,
    SearchState,
};
use crate::track::Track;

// What:     `Rng`, a seeded 64-bit xorshift generator.
// Why:      Random libraries and queries must be reproducible from the seed printed on failure.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        return self.0;
    }

    fn below(
        &mut self,
        bound: usize,
    ) -> usize {
        return usize::try_from(self.next() % (bound as u64)).unwrap_or(0);
    }

    fn pick<'a>(
        &mut self,
        items: &'a [&'a str],
    ) -> &'a str {
        return items[self.below(items.len())];
    }
}

// What:     Fragments random names are built from.
// Why:      A small alphabet with accents, compatibility forms, astral characters, an ideographic space, separators and
//           the capital dotted I makes collisions, ties and every normalization branch common.
const PIECES: &[&str] = &[
    "a",
    "b",
    "c",
    "ab",
    "ac",
    "ba",
    "cam",
    "Cam",
    "Camellia",
    "live",
    "Live",
    "at",
    "e",
    "E",
    "é",
    "É",
    "e\u{0301}",
    "ö",
    "o\u{0308}",
    "İ",
    "ß",
    "ｃａｍ",
    "カ",
    "か",
    "が",
    "夜",
    "\u{1F3B5}",
    "x\u{1D11E}",
    "\u{3000}",
    " ",
    " ",
    "-",
    "_",
    ".",
    "(",
    "[",
    "  ",
    "1",
    "2",
    "10",
    "Ω",
    "ς",
    "Σ",
    "東京",
    "ラジオ",
    "あいう",
    "사랑",
    "해요",
    "・",
    "「",
    "」",
    "、",
];

// What:     `random_name`, one display path built from the pieces.
// Why:      Depth 0 to 3 gives root files, one folder, subfolders, and empty, `.` and `..` segments.
fn random_name(rng: &mut Rng) -> String {
    let depth: usize = rng.below(4);
    let mut parts: Vec<String> = Vec::new();
    for _ in 0..depth {
        let segment: String = match rng.below(12) {
            0 => String::new(),
            1 => ".".to_string(),
            2 => "..".to_string(),
            3 => "Unfiled".to_string(),
            _ => (0..1 + rng.below(3))
                .map(|_| return rng.pick(PIECES))
                .collect(),
        };
        parts.push(segment);
    }
    let title: String = (0..1 + rng.below(4))
        .map(|_| return rng.pick(PIECES))
        .collect();
    let extension: &str = rng.pick(&[".flac", ".mp3", ".opus", "", ".", ".tar.gz"]);
    parts.push(format!("{title}{extension}"));
    return parts.join("/");
}

// What:     `random_query`, one query: a piece, two pieces, a prefix of a library name, or two terms.
// Why:      Queries must hit, miss, tie, cross separators and use several terms.
fn random_query(
    rng: &mut Rng,
    names: &[String],
) -> String {
    return match rng.below(5) {
        0 => rng.pick(PIECES).to_string(),
        1 => format!("{}{}", rng.pick(PIECES), rng.pick(PIECES)),
        2 => {
            let name: &String = &names[rng.below(names.len())];
            let count: usize = 1 + rng.below(6);
            name.rsplit('/')
                .next()
                .unwrap_or("")
                .chars()
                .take(count)
                .collect()
        }
        3 => format!("{} {}", rng.pick(PIECES), rng.pick(PIECES)),
        _ => rng
            .pick(&["a", "e", "c", "l", "ca", "li", "-", "(", " ", "x", "1"])
            .to_string(),
    };
}

// What:     `tracks_of`, the tracks the oracle searches.
// Why:      The oracle takes `Track` values; the index takes the display paths.
fn tracks_of(names: &[String]) -> Vec<Track> {
    return names
        .iter()
        .enumerate()
        .map(|(position, name)| {
            return Track {
                uri: format!("u{position}"),
                display_path: name.clone(),
            };
        })
        .collect();
}

// What:     `assert_same`, compares the index answer with the oracle answer for one query.
// Why:      Every parity test ends here, and a failure names the query and the first difference.
fn assert_same(
    index: &SearchIndex,
    names: &[String],
    query: &str,
    context: &str,
) {
    let expected: SearchState = oracle_search_library(query, &tracks_of(names), true);
    let actual: SearchState = index.search(query);
    assert_eq!(
        actual,
        expected,
        "{context}: query {query:?} over {} names",
        names.len()
    );
}

// What:     `index_of`, builds an index from names in one batch.
// Why:      Most cases need the whole library at once.
fn index_of(names: &[String]) -> SearchIndex {
    let mut index: SearchIndex = SearchIndex::new(1);
    index.append(prepare_batch(names));
    return index;
}

// What:     `strings`, owned names from literals.
// Why:      The fixed libraries are written as literals.
fn strings(literals: &[&str]) -> Vec<String> {
    return literals
        .iter()
        .map(|literal| return literal.to_string())
        .collect();
}

// What:     The fixed hostile library.
// Why:      Each name covers a rule that decides whether a track or folder appears and how it is named.
fn hostile_library() -> Vec<String> {
    return strings(&[
        "Cam.flac",
        "Camellia/Camellia Waltz.opus",
        "Camellia/Live at Camellia.flac",
        "Camellia/Scamper.mp3",
        "Camellia/Sub Folder/Cam (remix).flac",
        "Another Xronixle/Camellia/Intro.flac",
        "./Unfiled/Dot Prefixed.flac",
        "Unfiled/Plain.flac",
        "Unfiled/Sub/Deep.flac",
        "Unfiled",
        "Unfiled/",
        "//Rooted/Track.flac",
        "../Parent/Track.flac",
        "a//b/c.flac",
        "Café/Ö.flac",
        "Cafe/O.flac",
        "Mötley Crüe/Dr. Feelgood.mp3",
        "Ｔｏｋｙｏ/Ｃａｍ.flac",
        "藍月/鎖の少女.flac",
        "藍月/カ.flac",
        "Music\u{1F3B5}/x\u{1D11E} note.flac",
        "Istanbul/İstanbul.flac",
        "Istanbul/istanbul.flac",
        "Greek/ΟΔΟΣ.flac",
        "Spaces/\u{3000}Ideographic.flac",
        "Spaces/ trailing .flac",
        ".flac",
        "Hidden/.flac",
        "Dots/..flac",
        "Dots/a.b.c.flac",
        "Dots/a.b.c",
        "Dash/x-cam.flac",
        "Dash/x_cam.flac",
        "Dash/x.cam.flac",
        "Dash/x(cam.flac",
        "Dash/x[cam.flac",
        "Dash/x/cam.flac",
    ]);
}

// What:     The fixed hostile queries.
// Why:      Separators, brackets, quotes, control characters, comparisons and very long text must not break matching.
const HOSTILE_QUERIES: &[&str] = &[
    "",
    " ",
    "   ",
    "\t\n",
    "\u{3000}",
    "c",
    "C",
    "ca",
    "cam",
    "CAM",
    "cam ",
    " cam",
    "cam live",
    "live cam",
    "cam cam",
    "at",
    "unf",
    "unfiled",
    "Unfiled/",
    "-",
    "--",
    "_",
    ".",
    "(",
    "[",
    "/",
    "x-cam",
    "x cam",
    "x.cam",
    "a-b",
    "é",
    "e\u{0301}",
    "ö",
    "o",
    "İ",
    "i",
    "istanbul",
    "ß",
    "ss",
    "ｃａｍ",
    "カ",
    "か",
    "が",
    "夜",
    "藍月",
    "鎖",
    "\u{1F3B5}",
    "x\u{1D11E}",
    "ΟΔΟΣ",
    "οδοσ",
    "ς",
    "dr.",
    "feelgood",
    "10",
    "'; DROP TABLE t;--",
    "\\",
    "\"",
    "%",
    "*",
    "?",
    "^",
    "$",
    "\u{0}",
    "\u{200B}",
    "cam\u{0301}",
    "zzzzzz",
    "a b c d e f g h i j k l m n o p q r s t u v w x y z",
    "ａ",
    "Ａ",
    "ｱ",
    "..",
    "...",
];

// What:     The fixed library answers every hostile query exactly as the oracle does.
// Why:      This is the baseline parity case with hand-picked names and queries.
#[test]
fn hostile_library_matches_the_oracle_for_hostile_queries() {
    let names: Vec<String> = hostile_library();
    let index: SearchIndex = index_of(&names);
    for query in HOSTILE_QUERIES {
        assert_same(&index, &names, query, "hostile library");
    }
}

// What:     A very long query and a query of many terms match the oracle.
// Why:      Query length must not change the answer or panic.
#[test]
fn long_queries_match_the_oracle() {
    let names: Vec<String> = hostile_library();
    let index: SearchIndex = index_of(&names);
    assert_same(&index, &names, &"cam ".repeat(500), "many terms");
    assert_same(&index, &names, &"a".repeat(5000), "one long term");
}

// What:     Names that mix Japanese, Chinese, Korean and Latin scripts answer every query as the oracle does.
// Why:      D197 adds matching inside CJK runs, and the index and the oracle must agree on mixed scripts.
#[test]
fn mixed_script_names_match_the_oracle() {
    let names: Vec<String> = strings(&[
        "藍月/東京ラジオ.flac",
        "藍月/あいうえお.flac",
        "藍月/사랑해요.flac",
        "藍月/東京Music.flac",
        "藍月/「Music」.flac",
        "藍月/東京・ライブ.flac",
        "藍月/愛情故事.flac",
        "藍月/Scamper.flac",
        "藍月/東京Scamper.flac",
    ]);
    let index: SearchIndex = index_of(&names);
    for query in [
        "ラジオ",
        "いう",
        "랑해",
        "ㅏ",
        "music",
        "ライブ",
        "愛情",
        "cam",
        "東京",
        "東京 ラ",
    ] {
        assert_same(&index, &names, query, "mixed scripts");
    }
}

// What:     Seeded random libraries answer random queries as the oracle does.
// Why:      Random names reach combinations the fixed list does not, and the seed is printed on failure.
#[test]
fn random_libraries_match_the_oracle() {
    let (seeds, queries, base): (u64, usize, usize) = if cfg!(debug_assertions) {
        (2, 40, 250)
    } else {
        (6, 120, 400)
    };
    for seed in 1..=seeds {
        let mut rng: Rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let names: Vec<String> = (0..base + 150 * usize::try_from(seed).unwrap_or(0))
            .map(|_| return random_name(&mut rng))
            .collect();
        let index: SearchIndex = index_of(&names);
        for _ in 0..queries {
            let query: String = random_query(&mut rng, &names);
            assert_same(&index, &names, &query, &format!("seed {seed}"));
        }
    }
}

// What:     Tiering a bucket on several threads gives the answer of tiering it on one, which is the oracle's.
// Why:      The parallel scan only runs for buckets of 32,768 members, which the parity libraries never reach, so the
//           threshold is passed in: one forces every bucket onto several threads, the maximum keeps every bucket on one.
#[test]
fn the_parallel_scan_answers_as_the_sequential_scan_and_the_oracle() {
    let mut rng: Rng = Rng(0xA5A5_5A5A_1234_5679);
    let names: Vec<String> = (0..if cfg!(debug_assertions) { 600 } else { 2500 })
        .map(|_| return random_name(&mut rng))
        .collect();
    let index: SearchIndex = index_of(&names);
    let queries: usize = if cfg!(debug_assertions) { 40 } else { 150 };
    for _ in 0..queries {
        let query: String = random_query(&mut rng, &names);
        let parallel: SearchState = index.search_with(&query, 1);
        let sequential: SearchState = index.search_with(&query, usize::MAX);
        assert_eq!(
            parallel, sequential,
            "parallel and sequential differ for {query:?}"
        );
        assert_eq!(
            parallel,
            oracle_search_library(&query, &tracks_of(&names), true),
            "parallel differs from the oracle for {query:?}"
        );
    }
}

// What:     A library built from random batch splits answers exactly after every split, with single-character answers
//           cached before each append.
// Why:      D111 requires every track known at that moment to be searched; the cached answer plus the new tracks must
//           equal a fresh ranking, which is the merge the cache relies on.
#[test]
fn growing_library_stays_exact_between_batches() {
    let (last_seed, count): (u64, usize) = if cfg!(debug_assertions) {
        (11, 400)
    } else {
        (14, 900)
    };
    for seed in 11..=last_seed {
        let mut rng: Rng = Rng(seed.wrapping_mul(0xD6E8_FEB8_6659_FD93) | 1);
        let names: Vec<String> = (0..count).map(|_| return random_name(&mut rng)).collect();
        let mut index: SearchIndex = SearchIndex::new(1);
        let mut known: usize = 0;
        while known < names.len() {
            let size: usize = 1 + rng.below(120);
            let end: usize = (known + size).min(names.len());
            index.append(prepare_batch(&names[known..end]));
            known = end;
            let so_far: &[String] = &names[..known];
            for character in ["a", "e", "c", "l", "1", "é"] {
                assert_same(
                    &index,
                    so_far,
                    character,
                    &format!("seed {seed} after {known}"),
                );
            }
            for _ in 0..8 {
                let query: String = random_query(&mut rng, so_far);
                assert_same(
                    &index,
                    so_far,
                    &query,
                    &format!("seed {seed} after {known}"),
                );
            }
        }
    }
}

// What:     More matches than the cap produce a truncated list whose cut obeys the full order, including ties.
// Why:      Selection compares integer keys first and string keys only for ties; many equal-length names exercise the
//           tie path, and the truncated flag must stay true.
#[test]
fn many_equal_length_matches_are_cut_in_the_oracle_order() {
    let mut names: Vec<String> = Vec::new();
    for number in 0..1500_usize {
        let letter: char = char::from(b'a' + u8::try_from(number % 26).unwrap_or(0));
        names.push(format!("Artist {}/x{letter}{number:04}.flac", number % 7));
    }
    let index: SearchIndex = index_of(&names);
    for query in ["x", "xa", "xa00", "a", "artist", "artist 3", "x0"] {
        assert_same(&index, &names, query, "many ties");
    }
    match index.search("x") {
        SearchState::Results {
            items,
            truncated,
        } => {
            assert_eq!(items.len(), SEARCH_RESULT_LIMIT);
            assert!(truncated);
        }
        other => panic!("expected results, got {other:?}"),
    }
}

// What:     A real folder named `Unfiled` appears only when it has a subfolder or an `Unfiled/` track, and the
//           root-level group appears only when a root track starts with `Unfiled/`; a later batch can change that.
// Why:      The folder index rule decides it from all rows together, so appends must re-evaluate it, never cache it.
#[test]
fn the_unfiled_folder_rule_follows_later_batches() {
    let mut index: SearchIndex = SearchIndex::new(1);
    let mut names: Vec<String> = strings(&["./Unfiled/Dot.flac", "Plain.flac"]);
    index.append(prepare_batch(&names));
    assert_same(&index, &names, "unfiled", "dot-prefixed Unfiled only");
    let more: Vec<String> = strings(&["Unfiled/Real.flac"]);
    index.append(prepare_batch(&more));
    names.extend(more);
    assert_same(&index, &names, "unfiled", "after an Unfiled/ track");
    let rooted: Vec<String> = strings(&["Unfiled/"]);
    index.append(prepare_batch(&rooted));
    names.extend(rooted);
    assert_same(
        &index,
        &names,
        "unfiled",
        "after a root track starting with Unfiled/",
    );
}

// What:     The index counts what it holds and an empty index reports an empty inventory.
// Why:      The page distinguishes an empty query, an empty inventory and a no-match.
#[test]
fn an_empty_index_has_an_empty_inventory() {
    let index: SearchIndex = SearchIndex::new(3);
    assert_eq!(index.generation(), 3);
    assert_eq!(index.track_count(), 0);
    assert_eq!(index.search("cam"), SearchState::EmptyInventory);
    assert_eq!(index.search("  "), SearchState::EmptyQuery);
}

// What:     A folder result sorts before a track result that is equal in every other key.
// Why:      The relevance order breaks the last ties with the kind, then the position.
#[test]
fn a_folder_precedes_an_equal_track() {
    let names: Vec<String> = strings(&["Cam/Other.flac", "Cam.flac"]);
    let index: SearchIndex = index_of(&names);
    match index.search("cam") {
        SearchState::Results {
            items,
            ..
        } => {
            assert_eq!(items[0].kind, SearchResultKind::Folder);
            assert_eq!(items[1].kind, SearchResultKind::Track);
        }
        other => panic!("expected results, got {other:?}"),
    }
}

/// What:
///      `replacing_paths_matches_a_fresh_index_on_a_generated_library` swaps a generated library's
///      prefixed paths for relative ones and compares searches with a fresh index built from those paths.
/// Why:
///       After a swap,
///  Search must return the same rows in the same order as a fresh index,
///  with the new parent folders and folder names,
///  including after single-character answers were cached.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // build raw with "Music/<position>/" + name, then replace paths with name
/// // expect swapped.search(query) === fresh.search(query) for every query
/// ```
#[test]
fn replacing_paths_matches_a_fresh_index_on_a_generated_library() {
    let mut rng: Rng = Rng(0x5EED_1200_0000_0001);
    let count: usize = if cfg!(debug_assertions) { 120 } else { 300 };
    // Generate each track's relative path first so both libraries share the same names.
    let relative_names: Vec<String> = (0..count).map(|_| return random_name(&mut rng)).collect();
    // Give every old path a distinct `Music/<position>/` prefix, so old and new path orders differ.
    let raw_names: Vec<String> = relative_names
        .iter()
        .enumerate()
        .map(|(position, name)| return format!("Music/{position:04}/{name}"))
        .collect();
    // Build the index that will be swapped and the fresh index the swapped one must equal.
    let mut swapped: SearchIndex = index_of(&raw_names);
    let fresh: SearchIndex = index_of(&relative_names);
    // Warm the old single-character cache before swapping so stale answers would show.
    for character in ["a", "e", "c", "l", "1", "é"] {
        let warmed: SearchState = swapped.search(character);
        assert_ne!(
            warmed,
            SearchState::Unavailable,
            "warming {character} answers from the index"
        );
    }
    // Prepare the replacement off the index and apply it; every title survives the prefix strip.
    let replacement: Option<PathReplacement> = swapped.prepare_replacement(&relative_names);
    let prepared: PathReplacement = replacement.expect("stripping the prefix keeps every title");
    assert!(
        swapped.apply_replacement(prepared),
        "the prepared replacement applies"
    );
    // Every display path must be the new relative name.
    for (position, name) in relative_names.iter().enumerate() {
        assert_eq!(swapped.path(position), name.as_str(), "path {position}");
    }
    // Query the old folder name, common words, and every new top-level folder name.
    let mut queries: Vec<String> = strings(&[
        "music", "unfiled", "cam", "live", "a", "e", "c", "l", "1", "é",
    ]);
    for name in &relative_names {
        let (folder, segments) = crate::search_index_batch::folder_of(name);
        if let (Some(folder_name), true) = (folder, segments >= 2) {
            // `.to_string()` copies the borrowed folder name into a query string.
            queries.push(folder_name.to_string());
        }
    }
    // Add seeded random queries so ties, highlights and folder hits are all exercised.
    let random_query_count: usize = if cfg!(debug_assertions) { 60 } else { 160 };
    for _ in 0..random_query_count {
        queries.push(random_query(&mut rng, &relative_names));
    }
    for query in &queries {
        // The swapped index must match both a fresh index and the oracle for every query.
        assert_eq!(
            swapped.search(query),
            fresh.search(query),
            "swapped index differs from a fresh index for {query:?}"
        );
        assert_same(&swapped, &relative_names, query, "after a path swap");
    }
}

/// What:
///      `replacing_paths_updates_folders_and_parent_context` checks a folder result and a track row after a swap.
/// Why:
///       The old paths hid every folder under `Music`;
///  after the swap,
///  the folder table and each row's parent path and folder name must show the new top-level folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // before: search("rock") has no match; after swap: folder Rock and track row folderName "Rock"
/// ```
#[test]
fn replacing_paths_updates_folders_and_parent_context() {
    // Build the library under one shared `Music` folder so no `Rock` folder exists yet.
    let mut index: SearchIndex =
        index_of(&strings(&["Music/Rock/song.flac", "Music/Pop/tune.flac"]));
    assert_eq!(
        index.search("rock"),
        SearchState::NoMatch("rock".to_string()),
        "the old folder table has no Rock folder"
    );
    // Prepare and apply the replacement that removes the shared `Music` prefix.
    let replacement: Option<PathReplacement> =
        index.prepare_replacement(&strings(&["Rock/song.flac", "Pop/tune.flac"]));
    let prepared: PathReplacement = replacement.expect("the new paths keep both titles");
    assert!(index.apply_replacement(prepared), "the swap applies");
    // The query now finds the Rock folder result.
    match index.search("rock") {
        SearchState::Results {
            items,
            ..
        } => {
            assert_eq!(items.len(), 1, "only the Rock folder matches");
            assert_eq!(items[0].kind, SearchResultKind::Folder);
            assert_eq!(items[0].name, "Rock");
        }
        other => panic!("expected the Rock folder, got {other:?}"),
    }
    // The track row carries the new parent path and top-level folder name.
    match index.search("song") {
        SearchState::Results {
            items,
            ..
        } => {
            let row = items
                .iter()
                .find(|item| return item.kind == SearchResultKind::Track)
                .expect("the song track row is present");
            assert_eq!(row.folder_name, "Rock");
            assert_eq!(row.parent_context.as_deref(), Some("Rock"));
        }
        other => panic!("expected the song track, got {other:?}"),
    }
}

/// What:
///      `a_replacement_with_a_different_path_count_is_refused` asks to prepare replacements with too few and too many paths.
/// Why:
///       A replacement describes every appended track,
///  so another count must be refused and leave the index as it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(index.prepareReplacement(["Rock/song.flac"])).toBeUndefined();
/// expect(index.prepareReplacement([...three paths...])).toBeUndefined();
/// ```
#[test]
fn a_replacement_with_a_different_path_count_is_refused() {
    // Start from a two-track library whose old folder table has only `Music`.
    let index: SearchIndex = index_of(&strings(&["Music/Rock/song.flac", "Music/Pop/tune.flac"]));
    // One path is too few for two tracks.
    let too_short: Vec<String> = strings(&["Rock/song.flac"]);
    assert!(
        index.prepare_replacement(&too_short).is_none(),
        "one path for two tracks is refused"
    );
    // Three paths are too many for two tracks.
    let too_long: Vec<String> = strings(&["Rock/song.flac", "Pop/tune.flac", "Extra/late.flac"]);
    assert!(
        index.prepare_replacement(&too_long).is_none(),
        "three paths for two tracks are refused"
    );
    // Both refusals left the paths, count and search answer exactly as they were.
    assert_eq!(index.track_count(), 2);
    assert_eq!(index.path(0), "Music/Rock/song.flac");
    assert_eq!(
        index.search("rock"),
        SearchState::NoMatch("rock".to_string()),
        "the old folder table is still in place"
    );
}

/// What:
///      `a_replacement_that_changes_a_title_is_refused` changes one track's title while keeping the other.
/// Why:
///       The buckets and normalized titles stay after a swap,
///  so a path whose title differs must be refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(index.prepareReplacement(["Unfiled", "a/b.flac"])).toBeUndefined();
/// expect(index.prepareReplacement(["Music/Unfiled/", "a/b.flac"])).not.toBeUndefined();
/// ```
#[test]
fn a_replacement_that_changes_a_title_is_refused() {
    // The first path's file name is empty, so the new path `Unfiled` would change its title.
    let index: SearchIndex = index_of(&strings(&["Music/Unfiled/", "Music/a/b.flac"]));
    let changed_title: Vec<String> = strings(&["Unfiled", "a/b.flac"]);
    assert!(
        index.prepare_replacement(&changed_title).is_none(),
        "a path naming another title is refused"
    );
    // Keeping the first title lets the same second path through.
    let same_titles: Vec<String> = strings(&["Music/Unfiled/", "a/b.flac"]);
    assert!(
        index.prepare_replacement(&same_titles).is_some(),
        "the same titles are accepted"
    );
    // The refused preparation changed nothing in the index.
    assert_eq!(index.path(0), "Music/Unfiled/");
    assert_eq!(index.path(1), "Music/a/b.flac");
}

/// What:
///      `applying_a_replacement_after_an_append_is_refused` prepares a replacement and then appends a track.
/// Why:
///       An append changes the track count,
///  so the old prepared replacement no longer covers the index and must be refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const prepared = index.prepareReplacement(twoPaths);
/// index.append(prepareBatch(["Music/Extra/late.flac"]));
/// expect(index.applyReplacement(prepared)).toBe(false);
/// ```
#[test]
fn applying_a_replacement_after_an_append_is_refused() {
    // Prepare a replacement for the two initial tracks.
    let mut index: SearchIndex =
        index_of(&strings(&["Music/Rock/song.flac", "Music/Pop/tune.flac"]));
    let replacement: Option<PathReplacement> =
        index.prepare_replacement(&strings(&["Rock/song.flac", "Pop/tune.flac"]));
    let prepared: PathReplacement = replacement.expect("the new paths keep both titles");
    // Append a third track after preparation, changing the track count.
    let extra: Vec<String> = strings(&["Music/Extra/late.flac"]);
    index.append(prepare_batch(&extra));
    // Applying the two-track replacement must return false and leave everything as it was.
    assert!(
        !index.apply_replacement(prepared),
        "a replacement for two tracks is refused after a third is appended"
    );
    assert_eq!(index.track_count(), 3);
    assert_eq!(index.path(0), "Music/Rock/song.flac");
    assert_eq!(index.path(2), "Music/Extra/late.flac");
    assert_eq!(
        index.search("rock"),
        SearchState::NoMatch("rock".to_string()),
        "the old folder table is still in place"
    );
    assert!(
        matches!(index.search("late"), SearchState::Results { .. }),
        "the appended track stays searchable"
    );
}

/// What:
///      `replacing_paths_on_an_empty_index_is_accepted` swaps an empty path list into an empty index.
/// Why:
///       A library with no tracks still has a valid path count of zero,
///  and the swap must leave it empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const prepared = new SearchIndex(5).prepareReplacement([]);
/// expect(empty.applyReplacement(prepared!)).toBe(true);
/// expect(empty.search("cam")).toBe(SearchState.EmptyInventory);
/// ```
#[test]
fn replacing_paths_on_an_empty_index_is_accepted() {
    // An empty index accepts an empty replacement and stays empty.
    let mut index: SearchIndex = SearchIndex::new(5);
    let no_paths: Vec<String> = Vec::new();
    let replacement: Option<PathReplacement> = index.prepare_replacement(&no_paths);
    let prepared: PathReplacement =
        replacement.expect("an empty library accepts an empty replacement");
    assert!(index.apply_replacement(prepared), "the empty swap applies");
    assert_eq!(index.track_count(), 0);
    assert_eq!(index.path(0), "");
    assert_eq!(index.search("cam"), SearchState::EmptyInventory);
    assert_eq!(index.search("  "), SearchState::EmptyQuery);
    // A nonempty path list is still refused for an empty index.
    let one_path: Vec<String> = strings(&["a.flac"]);
    assert!(
        index.prepare_replacement(&one_path).is_none(),
        "one path for an empty index is refused"
    );
}

/// What:
///      `replacing_paths_drops_cached_single_character_answers` warms `x`,
///      then swaps paths whose order reverses.
/// Why:
///       Cached one-character answers remember the old display-path tie order,
///  so the swap must drop the cache.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // old paths ["A/x.flac", "B/x.flac"]; new paths ["Z/x.flac", "A/x.flac"]
/// // search("x") before the swap must not decide the order after the swap
/// ```
#[test]
fn replacing_paths_drops_cached_single_character_answers() {
    // Two equal titles had old path order [A/x, B/x] and new path order [A/x (track 1), Z/x (track 0)].
    let old_names: Vec<String> = strings(&["A/x.flac", "B/x.flac"]);
    let new_names: Vec<String> = strings(&["Z/x.flac", "A/x.flac"]);
    let mut swapped: SearchIndex = index_of(&old_names);
    let before: SearchState = swapped.search("x");
    assert_eq!(
        before,
        oracle_search_library("x", &tracks_of(&old_names), true),
        "the old cache is warmed from the old paths"
    );
    // Build the fresh index that the swapped index must match after dropping the cache.
    let fresh: SearchIndex = index_of(&new_names);
    let replacement: Option<PathReplacement> = swapped.prepare_replacement(&new_names);
    let prepared: PathReplacement = replacement.expect("both paths keep the title x");
    assert!(swapped.apply_replacement(prepared), "the swap applies");
    assert_eq!(
        swapped.search("x"),
        fresh.search("x"),
        "the swapped one-character answer matches a fresh index"
    );
}

// What:     The title-length vector holds `u32` entries, so each reserved entry costs four bytes.
// Why:      Counting twelve bytes per entry overstated the index by two thirds of that vector; an index holding only
//           reserved lengths makes the reported figure the vector's own size.
#[test]
fn heap_bytes_charges_a_title_length_at_four_bytes() {
    let mut index: SearchIndex = SearchIndex::new(1);
    index.nlen = Vec::with_capacity(250);
    let capacity: usize = index.nlen.capacity();
    assert_eq!(
        index.heap_bytes(),
        capacity * std::mem::size_of::<u32>(),
        "an index holding only reserved title lengths reports four bytes an entry"
    );
}

// What:     The two bucket maps are heap allocations that belong to the index.
// Why:      A bucket map with one empty list holds a table even when its lists have no capacity, and the reported
//           figure must count it.
#[test]
fn heap_bytes_counts_the_bucket_maps() {
    let mut index: SearchIndex = SearchIndex::new(1);
    index.by_first.insert('a', Vec::new());
    index.by_pair.insert(('a', 'b'), Vec::new());
    assert!(
        index.heap_bytes() > 0,
        "maps holding one key each are counted"
    );
}

// What:     The folder table and its slot map are heap allocations that belong to the index.
// Why:      Each folder record owns its name and normalized text and the slot map clones the name as a key; an index
//           whose folder holds a long name must report at least that text.
#[test]
fn heap_bytes_counts_the_folder_table_and_its_slot_map() {
    let mut index: SearchIndex = SearchIndex::new(1);
    let folder = FolderRecord {
        name: "A".repeat(1000),
        norm: String::new(),
        nlen: 0,
        nested_or_prefixed: false,
    };
    let record_name_bytes: usize = folder.name.capacity();
    index.folders = vec![folder];
    let slot_key = "B".repeat(1000);
    let slot_key_bytes: usize = slot_key.capacity();
    index.folder_slots.insert(slot_key, 0);
    assert!(
        index.heap_bytes() >= record_name_bytes + slot_key_bytes,
        "the folder record's name and the slot map's key are counted"
    );
}

// What:     The single-character answer cache is part of the index's memory.
// Why:      Answering a one-letter query stores a ranked answer in the cache, so the reported figure must grow.
#[test]
fn heap_bytes_counts_the_single_character_cache() {
    let names: Vec<String> = strings(&["Alpha/a.flac", "Beta/b.flac"]);
    let index: SearchIndex = index_of(&names);
    let before: usize = index.heap_bytes();
    match index.search("a") {
        SearchState::Results {
            ..
        } => {}
        other => panic!("expected results, got {other:?}"),
    }
    assert!(
        index.heap_bytes() > before,
        "the cached single-character answer is counted"
    );
}
